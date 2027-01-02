import concurrent.futures
import io
import json
import tempfile
import unittest
from datetime import datetime
from pathlib import Path
from unittest.mock import patch

import leaderboard as lb


class BoardTest(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.db = Path(d.name) / "test.db"
        lb.init(self.db)
        self.subject = lb.guest("a"*64)
        self.board = "invasion_score"

    def request(self, action, **payload):
        method = "GET" if action in ("me", "") else "POST"
        route = self.board + ("/" + action if action else "")
        return lb.execute(self.db, method, route, self.subject, payload)

    def play(self, score):
        uid = self.request("runs")["run_uid"]
        return self.request("submit", run_uid=uid, idempotency_key=uid, duration_ms=5000,
                            score_value=score)

    def defense(self, waves, kills, flawless, score, duration=12000):
        uid = self.request("runs")["run_uid"]
        return self.request("submit", run_uid=uid, idempotency_key=uid, duration_ms=duration,
                            score_value=score, metadata={"edition": "standard", "cleared": waves,
                                                         "wave_kills": kills, "flawless": flawless})

    def test_race_boards_keep_each_personal_fastest_three_laps(self):
        def run():
            return self.request("runs")["run_uid"]

        def finish(uid, lap=40000, added=3000, **fields):
            meta = dict(lap1_ms=lap + added, lap2_ms=lap, lap3_ms=lap, added_ms=added)
            meta.update(fields)
            with patch("leaderboard.time.time", return_value=now + 200):
                return self.request("submit", run_uid=uid, idempotency_key=uid,
                                    score_value=3 * lap + added, duration_ms=3 * lap, metadata=meta)

        now = int(lb.time.time())
        player = self.subject
        self.assertEqual(set(lb.RACE_BOARDS), {"race_central", "race_outer", "race_academy",
                                              "race_south", "race_double", "race_switchback"})
        for i, board in enumerate(lb.RACE_BOARDS):
            self.board = board
            self.subject = player
            self.assertEqual(self.request("")["total"], 0)
            uid = run()
            for other in lb.RACE_BOARDS:
                if board != other:
                    self.board = other
                    with self.assertRaises(lb.Denied):
                        finish(uid)
            self.board = board
            for bad in (dict(lap1_ms=None), dict(lap2_ms=1), dict(lap3_ms=40001),
                        dict(added_ms=0), dict(added_ms=True)):
                with self.assertRaises(lb.Denied):
                    finish(uid, **bad)
            result = finish(uid)
            self.assertEqual(finish(uid), result)
            self.assertEqual(finish(run(), 50000)["decision"], "ignored_not_better")
            self.assertEqual(finish(run(), 39000 + i)["decision"], "accepted")
            self.subject = lb.guest("b"*64)
            self.assertEqual(finish(run(), 38000)["rank"], 1)
        self.subject = player
        for i, self.board in enumerate(lb.RACE_BOARDS):
            self.assertEqual(self.request("me")["rank"], 2)
            self.assertEqual(self.request("")["entries"][1]["score_value"], 120000 + i * 3)
        self.board = "campus_trial"
        self.assertEqual(self.request("")["total"], 0)

    def test_defense_best_rank_and_isolation(self):
        self.play(1000)
        self.board = "library_defense"
        self.assertEqual(self.request("")["total"], 0)
        self.assertEqual(self.defense(1, 0, 0, 10000)["decision"], "accepted")
        self.defense(3, 5, 1, 30549)
        self.assertEqual(self.defense(3, 4, 2, 30499)["decision"], "ignored_not_better")
        mine = self.request("me")["my_entry"]
        self.assertEqual(mine["metadata"]["flawless"], 1)
        self.subject = lb.guest("b"*64)
        self.defense(3, 5, 2, 30599)
        self.assertEqual(self.request("me")["rank"], 1)
        self.assertEqual([r["score_value"] for r in self.request("")["entries"]], [30599, 30549])
        self.board = "invasion_score"
        self.assertEqual(self.request("")["total"], 1)
        self.board = "campus_trial"
        self.assertEqual(self.request("")["total"], 0)

    def test_defense_requires_realistic_matching_integer_fields_and_one_receipt(self):
        self.board = "library_defense"
        for fields in [(0, 0, 0, 0), (1, 13, 0, 11300), (1, 0, 1, 10099),
                       (2, 0, 1, 20098), (3, True, 0, 30100), (3, -1, 0, 29900),
                       (20, 85, 0, 208500), (20, 1, 0, 200100), (3, 5, 1, 30549, 5)]:
            with self.subTest(fields=fields), self.assertRaises(lb.Denied):
                self.defense(*fields)
        with self.assertRaises(lb.Denied):
            self.play(10000)
        self.assertEqual(self.request("")["total"], 0)
        uid = self.request("runs")["run_uid"]
        body = dict(run_uid=uid, idempotency_key=uid, duration_ms=5000, score_value=10000,
                    metadata=dict(cleared=1, wave_kills=0, flawless=0))
        once = self.request("submit", **body)
        self.assertEqual(self.request("submit", **body), once)
        self.assertEqual(self.request("")["total"], 1)
        self.board = "invasion_score"
        with self.assertRaises(lb.Denied):
            self.request("submit", **body)

    def test_defense_max_wave_and_equal_score_keep_first_result(self):
        self.board = "library_defense"
        for elapsed in (601000, 501000):
            with patch("leaderboard.time.time", return_value=1000):
                uid = self.request("runs")["run_uid"]
            with patch("leaderboard.time.time", return_value=1700):
                self.request("submit", run_uid=uid, idempotency_key=uid, score_value=208499,
                             duration_ms=elapsed, metadata=dict(cleared=20, wave_kills=84, flawless=19))
        self.assertEqual(self.request("me")["my_entry"]["duration_ms"], 601000)

    def test_identity_best_and_rename_existing_rows(self):
        self.play(1600)
        self.assertEqual(self.play(1200)["decision"], "ignored_not_better")
        self.play(3200)
        self.subject = lb.guest("b"*64)
        self.play(1800)
        self.subject = lb.guest("a"*64)
        self.assertEqual(self.request("me")["rank"], 1)
        self.board = "campus_trial"
        self.play(5000)
        self.request("profile", display_name="南湖之星")
        self.assertEqual(self.request("")["entries"][0]["display_name"], "南湖之星")
        self.board = "invasion_score"
        with self.assertRaises(lb.Denied):
            self.request("profile", display_name="第二次")
        self.assertEqual(self.request("")["entries"][0]["display_name"], "南湖之星")
        self.assertEqual(self.request("")["total"], 2)
        self.assertNotIn(self.subject, str(self.request("")))

    def test_editions_share_a_single_best_and_merge_verified_history(self):
        device = self.subject
        self.play(1100)
        self.board = "campus_trial"
        self.play(5000)
        self.subject = "verified-old-install"
        uid = self.request("runs")["run_uid"]
        self.request("submit", run_uid=uid, idempotency_key=uid, score_value=7000, duration_ms=7000)
        self.board = "invasion_score"
        uid = self.request("runs")["run_uid"]
        self.request("submit", run_uid=uid, idempotency_key=uid, score_value=4500,
                     duration_ms=8000, metadata={"edition": "pro"})
        self.request("profile", display_name="南湖同学")
        self.assertEqual(self.request("")["total"], 2)
        for _ in range(2):
            lb.merge_verified_device(self.db, device, self.subject)
        with self.assertRaises(ValueError):
            lb.merge_verified_device(self.db, lb.guest("b"*64), self.subject)
        self.assertEqual(self.play(1200)["decision"], "ignored_not_better")
        self.subject = device
        self.assertEqual(self.request("")["total"], 1)
        mine = self.request("me")
        self.assertEqual(mine["my_entry"]["score_value"], 4500)
        self.assertEqual(mine["my_entry"]["metadata"]["edition"], "pro")
        self.assertEqual(mine["display_name"], "南湖同学")
        with self.assertRaises(lb.Denied):
            self.request("profile", display_name="新名字")
        self.play(5300)
        self.assertEqual(self.request("")["total"], 1)
        self.board = "campus_trial"
        self.assertEqual(self.request("me")["my_entry"]["score_value"], 5000)
        self.assertEqual(self.request("")["total"], 1)

    def test_distinct_devices_with_the_same_name_are_not_merged(self):
        for key in ("a", "b"):
            self.subject = lb.guest(key*64)
            self.request("profile", display_name="同一个名字")
            self.play(3000)
        self.assertEqual(self.request("")["total"], 2)

    def test_server_clock_ends_at_same_time_next_month(self):
        for date, expected in [((2028, 1, 31), (2028, 2, 29)), ((2026, 12, 31), (2027, 1, 31))]:
            start = datetime(*date, 14, 30, tzinfo=lb.CN).timestamp()
            end = datetime(*expected, 14, 30, tzinfo=lb.CN).timestamp()
            self.assertEqual(lb.next_month(start), end)
        with patch("leaderboard.time.time", return_value=start):
            self.request("profile", display_name="小奶蛙")
        with patch("leaderboard.time.time", return_value=end - 1):
            with self.assertRaises(lb.Denied):
                self.request("profile", display_name="大奶蛙", next_change_at=0)
        with patch("leaderboard.time.time", return_value=end):
            self.request("profile", display_name="大奶蛙")

    def test_cannot_rename_via_score_or_use_another_device_receipt(self):
        uid = self.request("runs")["run_uid"]
        body = dict(run_uid=uid, idempotency_key=uid, duration_ms=1000, score_value=3000)
        with self.assertRaises(lb.Denied):
            self.request("submit", **body, display_name="非正常改名")
        self.subject = lb.guest("c"*64)
        with self.assertRaises(lb.Denied):
            self.request("submit", **body)
        self.subject = lb.guest("a"*64)
        receipt = self.request("submit", **body)
        body["score_value"] = 10000
        self.assertEqual(self.request("submit", **body), receipt)
        self.assertEqual(self.request("me")["my_entry"]["score_value"], 3000)

    def test_concurrent_rename_is_atomic(self):
        def attempt(name):
            try:
                self.request("profile", display_name=name)
                return 200
            except lb.Denied as e:
                return e.status
        with concurrent.futures.ThreadPoolExecutor(2) as pool:
            self.assertEqual(sorted(pool.map(attempt, ["新名字", "玩家1"])), [200, 429])

    def test_validation(self):
        for text in ["A", "1234567890123", "广告\n", "Ab c", "👻哈哈", "aDm1in", "官1方", "加微", "南\u200b湖"]:
            with self.assertRaises(lb.Denied, msg=text):
                self.request("profile", display_name=text)
        for text in ["南湖", "玩家123", "abcd12345678"]:
            lb.check_name(text)
        with self.assertRaises(lb.Denied):
            lb.guest(None)

    def test_trial_uses_fastest_time_and_name_is_not_a_device_key(self):
        self.board = "campus_trial"
        for token, times in [("a", [8200, 6600, 9000]), ("b", [7200])]:
            self.subject = lb.guest(token*64)
            self.request("profile", display_name="南湖玩家")
            for ms in times:
                uid = self.request("runs")["run_uid"]
                self.request("submit", run_uid=uid, idempotency_key=uid, duration_ms=ms, score_value=ms)
        rows = self.request("")["entries"]
        self.assertEqual([r["score_value"] for r in rows], [6600, 7200])
        self.assertEqual(self.request("me")["rank"], 2)

    def test_expired_and_cross_board_receipts(self):
        uid = self.request("runs")["run_uid"]
        body = dict(run_uid=uid, idempotency_key=uid, duration_ms=1000, score_value=1000)
        self.board = "campus_trial"
        with self.assertRaises(lb.Denied):
            self.request("submit", **body)
        self.board = "invasion_score"
        with patch("leaderboard.time.time", return_value=lb.time.time()+86500):
            with self.assertRaises(lb.Denied):
                self.request("submit", **body)
        self.assertEqual(self.request("")["total"], 0)

    def test_library_difficulties_keep_separate_bests_and_receipts(self):
        self.board = "library_defense"
        self.request("profile", display_name="南湖守卫")
        self.defense(2, 5, 1, 20599)
        standard = self.request("runs")["run_uid"]
        self.board = "library_relaxed"
        self.assertEqual(self.request("")["entries"], [])
        self.assertEqual(self.request("me")["display_name"], "南湖守卫")
        relaxed = self.request("runs")["run_uid"]
        packet = dict(score_value=30549, duration_ms=12000,
                      metadata=dict(cleared=3, wave_kills=5, flawless=1, edition="standard"))
        for board, wrong in (("library_defense", relaxed), ("library_relaxed", standard)):
            self.board = board
            with self.assertRaises(lb.Denied):
                self.request("submit", run_uid=wrong, idempotency_key=wrong, **packet)
        data = dict(run_uid=relaxed, idempotency_key=relaxed, **packet)
        accepted = self.request("submit", **data)
        self.assertEqual(accepted["decision"], "accepted")
        self.assertEqual(self.request("submit", **data), accepted)
        self.assertEqual(self.defense(3, 4, 2, 30499)["decision"], "ignored_not_better")
        self.assertEqual(self.request("me")["my_entry"]["metadata"], packet["metadata"])
        self.subject = lb.guest("b"*64)
        self.defense(3, 5, 2, 30599)
        self.assertEqual([row["score_value"] for row in self.request("")["entries"]], [30599, 30549])
        self.subject = lb.guest("a"*64)
        self.board = "library_defense"
        self.assertEqual(self.request("")["total"], 1)
        self.assertEqual(self.request("me")["my_entry"]["score_value"], 20599)

    def test_both_library_boards_reject_bad_metadata_or_timing(self):
        for self.board in ("library_defense", "library_relaxed"):
            with self.subTest(board=self.board):
                for fields in [(0, 0, 0, 0), (1, 13, 0, 11300), (1, 0, 1, 10099),
                               (3, True, 0, 30100), (3, 5, 1, 30550), (3, 5, 1, 30549, 5),
                               (3, 5, 1, 30549, 86400000)]:
                    with self.subTest(fields=fields), self.assertRaises(lb.Denied):
                        self.defense(*fields)
                uid = self.request("runs")["run_uid"]
                with self.assertRaises(lb.Denied):
                    self.request("submit", run_uid=uid, idempotency_key=uid, score_value=7,
                                 duration_ms=720, metadata={"mini_frogs": 92, "resumed": True})
                self.assertEqual(self.request("")["total"], 0)

    def test_local_web_assets_and_defense_round_trip(self):
        def call(method, path, data=None):
            raw = json.dumps(data).encode() if data else b""
            env = {"PATH_INFO": path, "REQUEST_METHOD": method, "wsgi.input": io.BytesIO(raw),
                   "CONTENT_LENGTH": str(len(raw)), "HTTP_X_LB_GUEST_TOKEN": "a"*64}
            reply = []
            with patch.object(lb, "DB", self.db):
                result = lb.app(env, lambda status, headers: reply.append((status, dict(headers))))
            self.assertEqual(reply[0][0], "200 OK")
            return reply[0][1]["Content-Type"], b"".join(result)

        for name, kind in (("touch.js", "text/javascript"), ("touch.css", "text/css"),
                           ("delivery.js", "text/javascript")):
            mime, content = call("GET", "/" + name)
            self.assertEqual(mime, kind)
            self.assertEqual(content, (lb.ROOT/"web"/name).read_bytes())
        for board in ("library_defense", "library_relaxed"):
            route = lb.PREFIX + board
            uid = json.loads(call("POST", route + "/runs", {"partition_key": "default"})[1])["data"]["run_uid"]
            data = {"run_uid": uid, "idempotency_key": uid, "duration_ms": 12000,
                    "score_value": 30549, "metadata": {"cleared": 3, "wave_kills": 5, "flawless": 1}}
            reply = json.loads(call("POST", route + "/submit", data)[1])["data"]
            self.assertEqual(reply["decision"], "accepted")
            rows = json.loads(call("GET", route)[1])["data"]["entries"]
            self.assertEqual(rows[0]["score_value"], 30549)
            self.assertEqual(rows[0]["metadata"], data["metadata"])
            mine = json.loads(call("GET", route + "/me")[1])["data"]["my_entry"]
            self.assertEqual(mine, rows[0])


if __name__ == "__main__":
    unittest.main()
