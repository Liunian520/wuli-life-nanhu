"""Offline consistency audit of the existing five ordinary Web QA log format.

Reads an explicitly selected archived log and optional trusted preview
manifest. Does not execute, approve, repair, or skip a test. Reports only
aggregate evidence and file identities, never raw log contents.
"""
from __future__ import annotations

import hashlib
import json
import math
import re
import sys

sys.dont_write_bytecode = True
from verify_local_preview import (Invalid, Parser, REQUIRED, OPTIONAL, bounded_text,
    canonical, check_ancestors, local_path, read_manifest, regular, reject_constant, reject_pairs)

LOG_LIMIT = 2 * 1024 * 1024
LINE_LIMIT = 256 * 1024
VERSION = 1
SUITES = ["ambient", "photo", "menu", "paper", "rain"]
TERMINAL = "PASS selected ordinary Web regression contracts"
LIMIT = "LIMIT: headless second tab did not cause observable genuine focus loss"
AMBIENT_DONE = "PASS: actual local ordinary gameplay PCM scheduling; no recorded audio served or listening claim"
SHA = re.compile(r"[0-9a-f]{64}")


def need(condition, message):
    if not condition:
        raise Invalid(message)


def keys(value, *names):
    need(isinstance(value, dict) and set(value) == set(names), "ordinary evidence fields differ")
    return value


def integer(value, minimum=0, maximum=100000000):
    need(type(value) is int and minimum <= value <= maximum, "invalid evidence count")
    return value


def finite(value, low=0., high=1e12):
    need(type(value) in (int, float) and math.isfinite(value) and low <= value <= high,
         "invalid evidence number")
    return value


def flag(value):
    need(type(value) is bool, "invalid evidence boolean")
    return value


def same(a, b):
    return canonical(a) == canonical(b)


def zero_errors(value):
    need(value == [], "ordinary evidence contains errors")


def array(value, minimum=0, maximum=1024):
    need(isinstance(value, list) and minimum <= len(value) <= maximum, "invalid evidence list")
    return value


def sha(value):
    need(isinstance(value, str) and SHA.fullmatch(value) is not None, "invalid WASM or frame identity")
    return value


def parse_json(text):
    try:
        return json.loads(text, object_pairs_hook=reject_pairs, parse_constant=reject_constant)
    except (ValueError, TypeError, RecursionError):
        raise Invalid("invalid or duplicate-key ordinary evidence JSON") from None


class Lines:
    def __init__(self, text):
        self.lines = [line for line in text.splitlines() if line.strip()]
        need(self.lines and all(len(line) <= LINE_LIMIT for line in self.lines), "ordinary log is empty or line exceeds bound")
        self.at = 0

    def peek(self):
        return self.lines[self.at] if self.at < len(self.lines) else None

    def take(self):
        need(self.peek() is not None, "ordinary log ended before required evidence")
        line = self.lines[self.at]
        self.at += 1
        return line

    def expect(self, token):
        need(self.take() == token, "ordinary log sequence or terminal marker differs")

    def json(self, prefix):
        line = self.take()
        need(line.startswith(prefix), "ordinary log expected evidence record missing")
        return parse_json(line[len(prefix):])

    def pretty(self):
        need(self.take() == "{", "ordinary rain summary missing")
        lines = ["{"]
        for _ in range(512):
            line = self.take()
            lines.append(line)
            if line == "}":
                return parse_json("\n".join(lines))
        raise Invalid("ordinary rain summary exceeds bound")


def policy(lines, expected):
    row = keys(lines.json("Local request policy "), "media", "foreign", "requests")
    need(integer(row["media"]) == 0, "recorded-media request present")
    foreign = integer(row["foreign"])
    local = integer(row["requests"], 1)
    marker = lines.take()
    prefix = "Preview WASM SHA256 "
    need(marker.startswith(prefix) and sha(marker[len(prefix):]) == expected, "ordinary WASM identity differs")
    return foreign, local


def audio_edges(row, ambient=False):
    if ambient:
        keys(row, "samples", "rate", "peak", "ends", "gain", "mode", "started", "stop", "ended")
        need(integer(row["samples"]) in (16800, 23040, 26400, 28800), "ambient length differs")
        need(integer(row["rate"]) == 24000, "ambient rate differs")
        finite(row["peak"], .002, .090001)
        finite(row["gain"], .000001, .25)
        finite(row["started"])
        for field in ("stop", "ended"):
            if row[field] is not None:
                finite(row[field])
    else:
        keys(row, "photo", "first", "last", "sign", "peak", "mode", "start", "stop", "ends")
        need(row["photo"] is True, "photo cue evidence differs")
        integer(row["first"])
        integer(row["last"])
        integer(row["sign"], 0, 4294967295)
        finite(row["peak"], .001, .039601)
        finite(row["start"])
        if row["stop"] is not None:
            finite(row["stop"])
    need(row["mode"] == "playing", "ordinary PCM display state differs")
    need(all(finite(value, 0., 0.)==0 for value in array(row["ends"],2,2)), "ordinary PCM endpoint differs")


def ambient_suite(lines):
    focus = 0
    for touch, pass_prefix in ((False, "PASS KEYBOARD "), (True, "PASS TOUCH EMULATOR ")):
        limited = lines.peek() == LIMIT
        if limited:
            lines.take()
        row = keys(lines.json("DETAIL "), "touch", "seen", "genuineFocusLost", "syntheticBlurEvent",
                   "blockedAudio", "events", "errors")
        need(row["touch"] is touch and row["syntheticBlurEvent"] is False, "ambient main profile differs")
        actual_focus = flag(row["genuineFocusLost"])
        need(limited == (not actual_focus), "ambient genuine-focus limitation missing or inconsistent")
        focus += int(actual_focus)
        need(integer(row["blockedAudio"]) == 0, "ambient media requested")
        zero_errors(row["errors"])
        events = array(row["events"], 4, 64)
        for event in events:
            audio_edges(event, ambient=True)
        need(sum(event["stop"] is not None for event in events) >= 2, "ambient stop evidence incomplete")
        seen = sorted(set(event["samples"] for event in events))
        need(row["seen"] == seen and (touch or {23040, 28800}.issubset(seen)), "ambient contexts missing")
        summary = keys(lines.json(pass_prefix), "seen", "events", "focus", "blockedAudio")
        need(same(summary, {"seen":seen, "events":len(events), "focus":actual_focus, "blockedAudio":0}),
             "ambient summary disagrees with detail")
    for touch in (False, True):
        row = keys(lines.json("PASS synthetic blur in fresh context (not genuine focus loss) "),
                   "touch", "syntheticBlurEvent", "genuineFocusLost", "events", "blockedAudio")
        need(row["touch"] is touch and row["syntheticBlurEvent"] is True
             and row["genuineFocusLost"] is False, "synthetic ambient focus evidence differs")
        need(integer(row["blockedAudio"]) == 0, "ambient media requested")
        events = array(row["events"], 1, 64)
        for event in events:
            audio_edges(event, ambient=True)
        need(any(event["stop"] is not None for event in events), "synthetic ambient stop absent")
    return {"main_profiles":2, "synthetic_event_profiles":2,
            "genuine_tab_focus_observed_profiles":focus}


def photo_suite(lines):
    for touch in (False, True):
        row = keys(lines.json("DETAIL "), "touch", "detectedPhotoTextureUploads", "realOrdinaryPhotoActions",
                   "mutedOrdinaryActionNoPCM", "pauseResumeNoReplay", "syntheticBlurActualSourceStop",
                   "genuineFocusLoss", "audioRequests", "events", "errors")
        need(row["touch"] is touch and row["realOrdinaryPhotoActions"] == 4
             and row["mutedOrdinaryActionNoPCM"] is True and row["pauseResumeNoReplay"] is True
             and row["syntheticBlurActualSourceStop"] is True and row["genuineFocusLoss"] is False,
             "photo ordinary action coverage differs")
        need(integer(row["audioRequests"]) == 0, "photo media requested")
        zero_errors(row["errors"])
        for upload in array(row["detectedPhotoTextureUploads"], 5, 5):
            keys(upload,"method","at","mode","matched","bytes","mismatch","sourceSize")
            need(upload["method"] in ("texImage2D","texSubImage2D") and upload["mode"]=="playing"
                 and upload["matched"] is True and integer(upload["bytes"])==518400
                 and integer(upload["mismatch"])==0, "photo texture equality proof differs")
            finite(upload["at"])
            for dim in array(upload["sourceSize"],2,2):
                integer(dim,1,16384)
        events = array(row["events"],4,4)
        for event in events:
            audio_edges(event)
        need(events[-1]["stop"] is not None, "photo synthetic stop absent")
        need(all(event["first"]==24 and event["last"]==1655 and event["sign"]==events[0]["sign"] for event in events), "photo cue signature differs")
        need(same(lines.json("PASS "),row), "photo summary disagrees with detail")
    return {"profiles":2, "verified_texture_uploads":10, "synthetic_event_profiles":2}


def frame(shot, label, setting):
    keys(shot,"label","mode","page","backing","css","focus","qa","sha256")
    need(shot["label"]==label and shot["mode"]=="menu"
         and shot["page"] == ("title" if label.startswith("title") else "panel"), "menu frame coverage differs")
    for name in ("backing","css"):
        for dim in array(shot[name],2,2):
            integer(dim,1,16384)
    flag(shot["focus"])
    qa=keys(shot["qa"],"settingsRead","lost")
    need(integer(qa["settingsRead"])==setting and integer(qa["lost"])==0, "menu initial settings or context loss differs")
    sha(shot["sha256"])


def menu_suite(lines):
    labels=["title-first","title-repeat","pause-first","pause-repeat","pause-resized",
            "pause-resized-reopened","pause-restored","pause-reopened"]
    for marker,touch,wh,alt in (("desktop",False,[1280,720],[1024,640]),
            ("landscape-touch",True,[844,390],[390,844]),
            ("portrait-touch",True,[320,568],[844,390])):
        row=keys(lines.json("DETAIL "),"id","width","height","touch","setting","shots","errors",
                 "mediaRequests","normalMenuAndMapHit","resizeResumeHit")
        need(row["id"]==marker and row["touch"] is touch and row["normalMenuAndMapHit"] is True
             and row["resizeResumeHit"] is True, "menu input/profile coverage differs")
        need([integer(row["width"],1,16384),integer(row["height"],1,16384)]==wh, "menu profile dimensions differ")
        setting=integer(row["setting"])
        zero_errors(row["errors"]);need(integer(row["mediaRequests"])==0,"menu media requested")
        shots=array(row["shots"],8,8)
        for shot,label in zip(shots,labels):
            frame(shot,label,setting)
            need(shot["css"] == (alt if label in ("pause-resized","pause-resized-reopened") else wh),
                 "menu resized/restored dimensions differ")
        need(same(lines.json("PASS "+marker+" "),[[shot[k] for k in ("label","page","backing","css")] for shot in shots]),
             "menu summary disagrees with detail")
    row=keys(lines.json("DETAIL "),"id","width","height","touch","calm","setting","shots","errors","mediaRequests","mode")
    need(row["id"]=="dynamic-desktop" and row["touch"] is False and row["calm"] is False
         and row["mode"]=="moving-title-only", "dynamic menu profile differs")
    need([integer(row["width"],1,16384),integer(row["height"],1,16384)]==[1280,720],"dynamic menu dimensions differ")
    setting=integer(row["setting"]);zero_errors(row["errors"]);need(integer(row["mediaRequests"])==0,"menu media requested")
    shots=array(row["shots"],2,2)
    for shot,label in zip(shots,labels[:2]):
        frame(shot,label,setting)
    need(shots[0]["sha256"]!=shots[1]["sha256"],"dynamic menu frame distinction absent")
    lines.expect("PASS dynamic title rendered twice dynamic-desktop")
    return {"profiles":4,"frame_state_records":26}


def paper_row(row):
    keys(row,"tag","kind","count","peak","first","last","mode","started","ended","stops","disconnects")
    need(row["kind"] in ("paper-open","paper-close","photo") and row["mode"] in ("map","playing"),"paper source differs")
    integer(row["count"]);finite(row["peak"],.001,.1)
    integer(row["first"]);integer(row["last"]);finite(row["started"])
    if row["ended"] is not None: finite(row["ended"])
    integer(row["stops"],0,1);integer(row["disconnects"],0,1)
    return row


def paper_suite(lines):
    pauses=0
    for touch in (False,True):
        row=keys(lines.json("DETAIL "),"touch","actualOrdinaryMapAndPhoto","syntheticBlurNotGenuine",
                 "open","close","blur","photo","muteResult","pausedSource","silenceCalls","mediaRequests","errors","allRows")
        need(row["touch"] is touch and row["actualOrdinaryMapAndPhoto"] is True and row["syntheticBlurNotGenuine"] is True,
             "ordinary paper profile differs")
        zero_errors(row["errors"]);need(integer(row["mediaRequests"])==0,"paper media requested")
        for field,kind,tag,count in (("open","paper-open","open-normal",3360),
                ("close","paper-close","close-normal",2400),("photo","photo","photo-normal",2400)):
            source=paper_row(row[field])
            need(source["kind"]==kind and source["tag"]==tag and source["count"]==count
                 and source["stops"]==0 and source["disconnects"]==1 and source["ended"] is not None,
                 "paper/photo natural release evidence differs")
        blur=paper_row(row["blur"]);need(blur["tag"]=="open-synthetic-blur" and blur["kind"]=="paper-open"
            and blur["stops"]==1 and blur["disconnects"]==1,"paper synthetic stop differs")
        paused=paper_row(row["pausedSource"]);need(paused["tag"]=="active-close-pause" and paused["kind"]=="paper-close"
            and paused["disconnects"]==1,"paper pause release differs")
        pauses+=paused["stops"]
        if touch:
            need(row["muteResult"] is None,"paper touch mute evidence differs")
            mute=None
        else:
            mute=paper_row(row["muteResult"]);need(mute["tag"]=="active-open-mute" and mute["kind"]=="paper-open" and mute["stops"]==1 and mute["disconnects"]==1,"paper real mute stop differs")
        calls=array(row["silenceCalls"],1,16)
        for call in calls:
            keys(call,"tag","at");finite(call["at"])
        need(any(call["tag"]=="active-close-pause" for call in calls),"paper pause cancellation call missing")
        if not touch:
            need(any(call["tag"]=="active-open-mute" for call in calls),"paper mute cancellation call missing")
        rows=array(row["allRows"],7,16)
        for source in rows: paper_row(source)
        expected_tags={"open-normal","close-normal","open-synthetic-blur","close-after-blur",
                       "photo-normal","open-before-active-pause","active-close-pause"}
        if not touch:
            expected_tags.add("active-open-mute")
        need(len(rows)==len(expected_tags) and {source["tag"] for source in rows}==expected_tags
             and all(any(same(row[field],source) for source in rows) for field in ("open","close","blur","photo","pausedSource"))
             and (touch or any(same(mute,source) for source in rows)),"paper source rows inconsistent")
        summary=keys(lines.json("PASS "),"touch","openDisconnect","closeDisconnect","paperBlurStops","paperBlurDisconnect",
                     "photoDisconnect","muteStops","pauseStops","silenceCallCount","mediaRequests","errors")
        need(same(summary,{"touch":touch,"openDisconnect":1,"closeDisconnect":1,"paperBlurStops":1,
                       "paperBlurDisconnect":1,"photoDisconnect":1,"muteStops":None if touch else 1,
                       "pauseStops":paused["stops"],"silenceCallCount":len(calls),"mediaRequests":0,"errors":[]}),
             "paper summary disagrees with detail")
    return {"profiles":2,"actual_active_pause_stops":pauses,"synthetic_event_profiles":2}


def rain_suite(lines):
    row=keys(lines.json("DETAIL "),"ordinaryRealUi","clearProof","rainProof","mediaRequests","errors","contactGroups","events")
    need(row["ordinaryRealUi"] is True and row["clearProof"] is True and row["rainProof"] is True,
         "ordinary rain weather witnesses missing")
    zero_errors(row["errors"]);need(integer(row["mediaRequests"])==0,"rain media requested")
    names=("dry-step","dry-landing","rain-step","rain-landing")
    groups=keys(row["contactGroups"],*names)
    counts={}
    for name in names:
        group=array(groups[name],1,64)
        counts[name]=[]
        for contact in group:
            keys(contact,"count","peak","rms","high","sign")
            counts[name].append(integer(contact["count"],1))
            finite(contact["peak"],.000001,1.)
            finite(contact["rms"],0.,1.);finite(contact["high"],0.,4.)
            integer(contact["sign"],0,4294967295)
        need(any((n==2760)==name.endswith("landing") for n in counts[name]),"rain contact kind evidence missing")
    events=array(row["events"],4,256)
    event_counts={name:[] for name in names}
    event_groups={name:[] for name in names}
    witnesses=set()
    for event in events:
        need(isinstance(event,dict),"rain event evidence differs")
        kind=event.get("kind")
        if kind=="ambient":
            keys(event,"tag","kind","count","rate","at","mode")
            witnesses.add(integer(event["count"]))
        else:
            need(kind in ("contact","roam"),"rain event kind differs")
            keys(event,"tag","kind","count","rate","at","mode","peak","rms","differenceEnergy","first","last","sign")
            finite(event["peak"],0.,1.);finite(event["rms"],0.,1.);finite(event["differenceEnergy"],0.,4.)
            integer(event["first"],-1);integer(event["last"],-1);integer(event["sign"],0,4294967295)
            if kind=="contact":
                need(event["tag"] in event_counts,"unexpected ordinary contact evidence tag")
                event_counts[event["tag"]].append(integer(event["count"],1))
                event_groups[event["tag"]].append({"count":event["count"],"peak":event["peak"],
                    "rms":event["rms"],"high":event["differenceEnergy"],"sign":event["sign"]})
        need(event["mode"]=="playing" and integer(event["rate"])==24000,"ordinary rain event state differs")
        finite(event["at"])
    need({23040,28800}.issubset(witnesses) and event_counts==counts and same(event_groups,groups),"rain contact/witness evidence disagrees")
    summary=keys(lines.pretty(),"clear","rain","contactCounts","mediaRequests","errors")
    need(same(summary,{"clear":True,"rain":True,"contactCounts":counts,"mediaRequests":0,"errors":[]}),
         "rain summary disagrees with detail")
    return {"ordinary_weather_contexts":2,"contact_groups":4}


def audit(text, expected):
    lines=Lines(text)
    need(sha(expected)==expected,"expected WASM identity required")
    coverage={}
    foreign=local=0
    for name,check in (("ambient",ambient_suite),("photo",photo_suite),("menu",menu_suite),("paper",paper_suite),("rain",rain_suite)):
        lines.expect(f"=== Ordinary {name} ===")
        if name=="rain":
            a,b=policy(lines,expected)
            coverage[name]=check(lines)
        else:
            coverage[name]=check(lines)
            a,b=policy(lines,expected)
            if name=="ambient":
                lines.expect(AMBIENT_DONE)
        foreign+=a;local+=b
    lines.expect(TERMINAL)
    need(lines.peek() is None,"ordinary log has trailing or concatenated evidence")
    return {"schema":VERSION,"kind":"ordinary-web-log-consistency","suites":SUITES,
            "expected_wasm_sha256":expected,"coverage":coverage,
            "request_policy":{"recorded_media_requests":0,"foreign_attempts_blocked":foreign,"local_requests":local},
            "log_consistency_only":True,"execution_or_approval_attestation":False}


def expected_manifest(raw):
    manifest=read_manifest(raw)
    entries=array(manifest["files"],7,14)
    names=set();result=None
    for row in entries:
        keys(row,"name","size","sha256")
        name=row["name"]
        need(isinstance(name,str) and name in REQUIRED|OPTIONAL and name not in names,"expected preview manifest inventory differs")
        names.add(name);integer(row["size"],1,96*1024*1024);identity=sha(row["sha256"])
        if name=="nanhu.wasm": result=identity
    need(REQUIRED.issubset(names) and result is not None,"expected preview manifest lacks WASM identity")
    return result


def main(argv=None):
    try:
        parser=Parser(prog="audit_ordinary_web_log.py",description=__doc__)
        parser.add_argument("log",help="absolute archived ordinary five-suite stdout log")
        expected=parser.add_mutually_exclusive_group(required=True)
        expected.add_argument("--wasm-sha256",help="trusted expected WASM SHA256")
        expected.add_argument("--preview-manifest",help="absolute trusted preview manifest JSON")
        args=parser.parse_args(argv)
        identity=sha(args.wasm_sha256.lower()) if args.wasm_sha256 else expected_manifest(args.preview_manifest)
        p=local_path(args.log);check_ancestors(p);st=regular(p,LOG_LIMIT);data=bounded_text(p,st)
        try: text=data.decode("utf-8-sig")
        except UnicodeError: raise Invalid("ordinary log must be UTF-8") from None
        result=audit(text,identity)
        result["log_sha256"]=hashlib.sha256(data).hexdigest()
        print(json.dumps(result,sort_keys=True,indent=2))
        return 0
    except Invalid as error:
        print(json.dumps({"ok":False,"error":str(error),"log_consistency_only":True,
                          "execution_or_approval_attestation":False}))
        return 1
    except Exception:
        print(json.dumps({"ok":False,"error":"ordinary log or expected identity unavailable or inconsistent",
                          "log_consistency_only":True,"execution_or_approval_attestation":False}))
        return 1


if __name__=="__main__":
    sys.exit(main())
