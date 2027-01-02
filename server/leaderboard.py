"""Nanhu ranking service. Standalone mode is loopback-only, for guest play."""
import calendar
import hashlib
import json
import re
import secrets
import sqlite3
import time
from contextlib import closing
from datetime import datetime, timedelta, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DB = ROOT / "output" / "nanhu-board.sqlite3"
DENY = (ROOT / "assets/leaderboard-deny.txt").read_text("utf8").split()
CN = timezone(timedelta(hours=8))
PREFIX = "/api/v1/app/leaderboards/"
LIBRARY_BOARDS = ("library_defense", "library_relaxed")
# Conservative per-lap bounds from the three road lengths and boost top speed.
RACE_BOARDS = {"race_central": 15000, "race_outer": 20000, "race_academy": 9000,
               "race_south": 27000, "race_double": 35000, "race_switchback": 18000}
ORDERS = {"invasion_score": "DESC", "campus_trial": "ASC", **dict.fromkeys(LIBRARY_BOARDS, "DESC"),
          **dict.fromkeys(RACE_BOARDS, "ASC")}
SCHEMA = """
CREATE TABLE IF NOT EXISTS players(
 subject TEXT PRIMARY KEY, name TEXT NOT NULL, next_change INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS runs(
 uid TEXT PRIMARY KEY, subject TEXT NOT NULL, board TEXT NOT NULL, started INTEGER NOT NULL,
 receipt TEXT
);
CREATE TABLE IF NOT EXISTS best(
 subject TEXT NOT NULL, board TEXT NOT NULL, score INTEGER NOT NULL,
 duration INTEGER NOT NULL, metadata TEXT NOT NULL, achieved INTEGER NOT NULL,
 PRIMARY KEY(board,subject)
);
CREATE TABLE IF NOT EXISTS device_aliases(
 legacy TEXT PRIMARY KEY, device TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ranking ON best(board,score,achieved,subject);
"""


class Denied(Exception):
    def __init__(self, message, status=422):
        super().__init__(message)
        self.status = status


def next_month(now):
    t = datetime.fromtimestamp(now, CN)
    year, month = t.year + (t.month == 12), t.month % 12 + 1
    day = min(t.day, calendar.monthrange(year, month)[1])
    return int(t.replace(year=year, month=month, day=day).timestamp())


def check_name(name):
    if not isinstance(name, str) or not re.fullmatch(r"[a-zA-Z0-9一-鿿]{2,12}", name):
        raise Denied("请使用 2 至 12 个汉字、英文字母或数字")
    folded = name.lower()
    simple = re.sub("[0-9]", "", folded)
    if any(w in folded or w in simple for w in DENY):
        raise Denied("昵称含有违规内容，请换一个")


def profile(name, until, now):
    return {"display_name": name, "next_change_at":
            datetime.fromtimestamp(until, CN).strftime("%Y-%m-%d %H:%M:%S") if until > now else ""}


def guest(token):
    if not re.fullmatch(r"[a-f0-9]{64}", token or ""):
        raise Denied("无法读取本机身份", 401)
    return "guest:" + hashlib.sha256(token.encode()).hexdigest()


def init(path):
    with closing(sqlite3.connect(path)) as db:
        db.executescript(SCHEMA)


def merge_verified_device(path, device, legacy):
    """Offline migration for a server-verified, device-exclusive legacy identity.

    Never accept a binding from client input, a display name, or an IP address.
    Account identities shared across devices require per-run provenance instead.
    """
    if not re.fullmatch(r"guest:[a-f0-9]{64}", device) or not legacy or legacy == device:
        raise ValueError("invalid device binding")
    with closing(sqlite3.connect(path, timeout=10)) as db, db:
        db.execute("BEGIN IMMEDIATE")
        bound = db.execute("SELECT device FROM device_aliases WHERE legacy=?", (legacy,)).fetchone()
        if bound == (device,):
            return
        if bound or db.execute("SELECT 1 FROM device_aliases WHERE legacy=? OR device=?",
                               (device, legacy)).fetchone():
            raise ValueError("ambiguous device binding")
        if not db.execute("SELECT 1 FROM players WHERE subject=?", (legacy,)).fetchone():
            raise ValueError("unknown legacy subject")
        # Keep the most recently changed nickname and the stricter cooldown.
        db.execute("""INSERT INTO players SELECT ?,name,next_change FROM players WHERE subject=?
            ON CONFLICT(subject) DO UPDATE SET name=excluded.name, next_change=excluded.next_change
            WHERE excluded.next_change > players.next_change""", (device, legacy))
        for board, order in ORDERS.items():
            best = db.execute(f"""SELECT score,duration,metadata,achieved FROM best
                WHERE board=? AND subject IN (?,?) ORDER BY score {order}, achieved, subject LIMIT 1""",
                              (board, device, legacy)).fetchone()
            if best:
                db.execute("DELETE FROM best WHERE board=? AND subject IN (?,?)", (board, device, legacy))
                db.execute("INSERT INTO best VALUES(?,?,?,?,?,?)", (device, board, *best))
        db.execute("UPDATE runs SET subject=? WHERE subject=?", (device, legacy))
        db.execute("INSERT INTO device_aliases VALUES(?,?)", (legacy, device))
        db.execute("DELETE FROM players WHERE subject=?", (legacy,))


def ranking(db, board, subject=None):
    # Stable, unique ranks even when two players complete in the same second.
    sql = f"""WITH ranked AS (
        SELECT ROW_NUMBER() OVER (ORDER BY score {ORDERS[board]}, achieved, b.subject) AS rank,
        b.subject, p.name, score, duration, metadata FROM best b
        JOIN players p ON b.subject=p.subject WHERE board=?
    ) SELECT * FROM ranked """
    if subject is None:
        rows = db.execute(sql + "ORDER BY rank LIMIT 10", (board,))
    else:
        rows = db.execute(sql + "WHERE subject=?", (board, subject))
    return [dict(rank=n, display_name=name, score_value=score, duration_ms=duration,
                 metadata=json.loads(meta)) for n, _, name, score, duration, meta in rows]


def defense_result(score, duration, meta):
    """Rebuild scores from completed waves, actual kills and clean defenses."""
    cleared, kills, flawless = (meta.get(k) for k in ("cleared", "wave_kills", "flawless"))
    if not all(type(v) is int for v in (cleared, kills, flawless)):
        raise Denied("守馆数据不完整")
    if not (1 <= cleared <= 214748 and 0 <= flawless < cleared and
            0 <= kills <= 12 + 4 * min(cleared - 1, 18)):
        raise Denied("守馆波次或击败数无效")
    bonus = 99 * flawless // max(1, cleared - 1)
    if score != cleared * 10000 + kills * 100 + bonus:
        raise Denied("守馆分数与波次不符")

    # Conservative lower bound. Even at maximum difficulty the shortest
    # spawn interval is 0.31 * 0.54 seconds. First spawns are immediate.
    growing = min(cleared - 1, 18)
    gaps = growing * (11 + 2 * (growing - 1)) + (cleared - 1 - growing) * 83
    if duration < 160 * (gaps + max(kills - 1, 0)):
        raise Denied("守馆用时过短")
    return dict(cleared=cleared, wave_kills=kills, flawless=flawless)


def submit(db, board, subject, payload, now):
    uid = payload.get("run_uid")
    if not isinstance(uid, str) or uid != payload.get("idempotency_key"):
        raise Denied("开局回执无效")
    row = db.execute("SELECT started,receipt FROM runs WHERE uid=? AND board=? AND subject=?",
                     (uid, board, subject)).fetchone()
    if not row or now - row[0] > 86400:
        raise Denied("开局回执无效或已过期")
    if row[1]:
        return json.loads(row[1])
    score, duration = payload.get("score_value"), payload.get("duration_ms")
    if (type(score) is not int or not 0 <= score <= 2**31 - 1 or
            type(duration) is not int or not 0 < duration <= (now-row[0]+15)*1000 or
            (board == "campus_trial" and score != duration)):
        raise Denied("成绩或时间无效")
    meta = payload.get("metadata", {})
    if not isinstance(meta, dict):
        raise Denied("对局信息无效")
    clean = defense_result(score, duration, meta) if board in LIBRARY_BOARDS else {}
    if board in RACE_BOARDS:
        laps = [meta.get(f"lap{i}_ms") for i in range(1, 4)]
        added = meta.get("added_ms")
        if (any(type(lap) is not int or lap < RACE_BOARDS[board] for lap in laps) or
                type(added) is not int or added < 0 or added % 100 or
                duration < 3 * RACE_BOARDS[board] or score > 86400000 or
                score != sum(laps) or duration + added != score):
            raise Denied("飞车圈速、罚时与总用时不符")
        clean = dict(lap1_ms=laps[0], lap2_ms=laps[1], lap3_ms=laps[2], added_ms=added)
    for key in ("grade", "major", "vehicle"):
        value = meta.get(key)
        if isinstance(value, str) and re.fullmatch(r"[a-zA-Z0-9一-鿿 +·-]{1,24}", value):
            clean[key] = value
    if meta.get("edition") in ("standard", "pro"):
        clean["edition"] = meta["edition"]
    integrity = meta.get("integrity_pct")
    if type(integrity) is int and 0 <= integrity <= 100:
        clean["integrity_pct"] = integrity
    op = ">" if ORDERS[board] == "DESC" else "<"
    changed = db.execute(f"""INSERT INTO best VALUES(?,?,?,?,?,?)
        ON CONFLICT(board,subject) DO UPDATE SET score=excluded.score, duration=excluded.duration,
        achieved=excluded.achieved, metadata=excluded.metadata WHERE excluded.score {op} best.score""",
                         (subject, board, score, duration, json.dumps(clean), now)).rowcount
    result = {"decision": "accepted" if changed else "ignored_not_better",
              "rank": ranking(db, board, subject)[0]["rank"],
              "total": db.execute("SELECT count(*) FROM best WHERE board=?", (board,)).fetchone()[0]}
    db.execute("UPDATE runs SET receipt=? WHERE uid=?", (json.dumps(result), uid))
    return result


def execute(path, method, route, subject, payload):
    """subject is supplied by trusted authentication middleware, never by request JSON."""
    board, _, action = route.partition("/")
    if board not in ORDERS or (method, action) not in {
        ("GET", ""), ("GET", "me"), ("POST", "profile"), ("POST", "runs"), ("POST", "submit")
    }:
        raise Denied("榜单或操作不存在", 404)
    with closing(sqlite3.connect(path, timeout=10)) as db, db:
        if not action:
            db.execute("BEGIN")
            return {"entries": ranking(db, board),
                    "total": db.execute("SELECT count(*) FROM best WHERE board=?", (board,)).fetchone()[0]}
        if not subject:
            raise Denied("身份无效", 401)
        # Read and advance the cooldown under the same lock, including across boards.
        db.execute("BEGIN IMMEDIATE")
        alias = db.execute("SELECT device FROM device_aliases WHERE legacy=?", (subject,)).fetchone()
        if alias:
            subject = alias[0]
        now = int(time.time())
        initial = "南湖" + hashlib.sha256(subject.encode()).hexdigest()[:8]
        db.execute("INSERT OR IGNORE INTO players(subject,name) VALUES(?,?)", (subject, initial))
        name, until = db.execute("SELECT name,next_change FROM players WHERE subject=?", (subject,)).fetchone()
        if action == "profile":
            new = payload.get("display_name")
            check_name(new)
            if new != name:
                if now < until:
                    raise Denied("下次可改名时间 " + profile(name, until, now)["next_change_at"], 429)
                name, until = new, next_month(now)
                db.execute("UPDATE players SET name=?,next_change=? WHERE subject=?", (name, until, subject))
            return profile(name, until, now)
        if action == "me":
            mine = ranking(db, board, subject)
            return dict(profile(name, until, now), rank=mine[0]["rank"] if mine else None,
                        total=db.execute("SELECT count(*) FROM best WHERE board=?", (board,)).fetchone()[0],
                        is_public_listed=bool(mine), my_entry=mine[0] if mine else None)
        if "display_name" in payload:
            raise Denied("请单独修改昵称")
        if action == "runs":
            uid = secrets.token_hex(24)
            db.execute("DELETE FROM runs WHERE started<?", (now-86400,))
            db.execute("INSERT INTO runs VALUES(?,?,?,?,NULL)", (uid, subject, board, now))
            return {"run_uid": uid, "partition_key": "default"}
        return submit(db, board, subject, payload, now)


def app(env, respond):
    path, method = env["PATH_INFO"], env["REQUEST_METHOD"]
    files = {
        "/": ("text/html; charset=utf-8", ROOT/"web/index.html"),
        "/touch.css": ("text/css", ROOT/"web/touch.css"),
        "/touch.js": ("text/javascript", ROOT/"web/touch.js"),
        "/delivery.js": ("text/javascript", ROOT/"web/delivery.js"),
        "/controls.js": ("text/javascript", ROOT/"web/controls.js"),
        "/mq_js_bundle.js": ("text/javascript", ROOT/"web/mq_js_bundle.js"),
        "/nanhu.wasm": ("application/wasm", ROOT/"target/wasm32-unknown-unknown/release/nanhu.wasm"),
    }
    if method == "GET" and path in files:
        mime, resource = files[path]
        if resource.is_file():
            respond("200 OK", [("Content-Type", mime), ("Cache-Control", "no-store")])
            return [resource.read_bytes()]
    try:
        if not path.startswith(PREFIX):
            raise Denied("请求路径错误", 404)
        route = path[len(PREFIX):]
        subject = None
        if "/" in route:
            if env.get("HTTP_AUTHORIZATION") or env.get("HTTP_X_LB_LEASE_TOKEN"):
                raise Denied("本地测试仅使用游客身份", 401)
            subject = guest(env.get("HTTP_X_LB_GUEST_TOKEN"))
        size = int(env.get("CONTENT_LENGTH") or 0)
        if not 0 <= size <= 8192:
            raise Denied("请求过长")
        payload = json.loads(env["wsgi.input"].read(size)) if size else {}
        if not isinstance(payload, dict):
            raise Denied("请求格式错误")
        result = {"ok": True, "data": execute(DB, method, route, subject, payload)}
        status = "200 OK"
    except Denied as e:
        status, result = f"{e.status} Rejected", {"ok": False, "message": str(e)}
    except (ValueError, RecursionError):
        status, result = "400 Bad Request", {"ok": False, "message": "请求格式错误"}
    respond(status, [("Content-Type", "application/json; charset=utf-8"), ("Cache-Control", "no-store")])
    return [json.dumps(result, ensure_ascii=False).encode()]


if __name__ == "__main__":
    from wsgiref.simple_server import make_server
    DB.parent.mkdir(exist_ok=True)
    init(DB)
    with make_server("127.0.0.1", 19792, app) as httpd:
        httpd.serve_forever()
