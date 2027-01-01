"""Synthetic log-format fixtures; these do not execute any ordinary Web test."""
import contextlib
from io import StringIO
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
import audit_ordinary_web_log as audit
from verify_local_preview import REQUIRED, bundle_digest

HASH = "a" * 64


def compact(value):
    return json.dumps(value, separators=(",", ":"))


def synthetic_log():
    lines=[]
    def record(prefix,row): lines.append(prefix+compact(row))
    def open_suite(name): lines.append(f"=== Ordinary {name} ===")
    def policy():
        record("Local request policy ",{"media":0,"foreign":1,"requests":7})
        lines.append("Preview WASM SHA256 "+HASH)
    def ambient_event(count,stopped):
        return {"samples":count,"rate":24000,"peak":.02,"ends":[0,0],"gain":.05,"mode":"playing",
                "started":1,"stop":2 if stopped else None,"ended":3}
    open_suite("ambient")
    for touch,prefix in ((False,"PASS KEYBOARD "),(True,"PASS TOUCH EMULATOR ")):
        lines.append(audit.LIMIT)
        row={"touch":touch,"seen":[23040,28800],"genuineFocusLost":False,"syntheticBlurEvent":False,
             "blockedAudio":0,"events":[ambient_event(23040,False),ambient_event(28800,False),
                                        ambient_event(23040,True),ambient_event(28800,True)],"errors":[]}
        record("DETAIL ",row)
        record(prefix,{"seen":row["seen"],"events":4,"focus":False,"blockedAudio":0})
    for touch in (False,True):
        record("PASS synthetic blur in fresh context (not genuine focus loss) ",
               {"touch":touch,"syntheticBlurEvent":True,"genuineFocusLost":False,
                "events":[ambient_event(23040,True)],"blockedAudio":0})
    policy();lines.append(audit.AMBIENT_DONE)
    open_suite("photo")
    for touch in (False,True):
        uploads=[{"method":"texImage2D","at":1,"mode":"playing","matched":True,
                  "bytes":518400,"mismatch":0,"sourceSize":[1280,720]} for _ in range(5)]
        events=[{"photo":True,"first":24,"last":1655,"sign":42,"peak":.01,"mode":"playing",
                 "start":1,"stop":2 if i==3 else None,"ends":[0,0]} for i in range(4)]
        row={"touch":touch,"detectedPhotoTextureUploads":uploads,"realOrdinaryPhotoActions":4,
             "mutedOrdinaryActionNoPCM":True,"pauseResumeNoReplay":True,"syntheticBlurActualSourceStop":True,
             "genuineFocusLoss":False,"audioRequests":0,"events":events,"errors":[]}
        record("DETAIL ",row);record("PASS ",row)
    policy()
    open_suite("menu")
    labels=["title-first","title-repeat","pause-first","pause-repeat","pause-resized",
            "pause-resized-reopened","pause-restored","pause-reopened"]
    def frame(label,wh,identity=HASH):
        return {"label":label,"mode":"menu","page":"title" if label.startswith("title") else "panel",
                "backing":wh,"css":wh,"focus":True,"qa":{"settingsRead":8520,"lost":0},"sha256":identity}
    for name,touch,wh,alt in (("desktop",False,[1280,720],[1024,640]),("landscape-touch",True,[844,390],[390,844]),
                              ("portrait-touch",True,[320,568],[844,390])):
        shots=[frame(label,alt if "resized" in label else wh) for label in labels]
        row={"id":name,"width":wh[0],"height":wh[1],"touch":touch,"setting":8520,"shots":shots,
             "errors":[],"mediaRequests":0,"normalMenuAndMapHit":True,"resizeResumeHit":True}
        record("DETAIL ",row);record("PASS "+name+" ",[[shot[k] for k in ("label","page","backing","css")] for shot in shots])
    record("DETAIL ",{"id":"dynamic-desktop","width":1280,"height":720,"touch":False,"calm":False,
                      "setting":8520,"shots":[frame(labels[0],[1280,720]),frame(labels[1],[1280,720],"b"*64)],
                      "errors":[],"mediaRequests":0,"mode":"moving-title-only"})
    lines.append("PASS dynamic title rendered twice dynamic-desktop");policy()
    open_suite("paper")
    def row(tag,kind,stops=0):
        return {"tag":tag,"kind":kind,"count":3360 if kind=="paper-open" else 2400,
                "peak":.02,"first":1,"last":1000,"mode":"map" if kind=="paper-open" else "playing",
                "started":1,"ended":3,"stops":stops,"disconnects":1}
    for touch in (False,True):
        opened=row("open-normal","paper-open");closed=row("close-normal","paper-close")
        blur=row("open-synthetic-blur","paper-open",1);photo=row("photo-normal","photo")
        paused=row("active-close-pause","paper-close",0 if touch else 1)
        mute=None if touch else row("active-open-mute","paper-open",1)
        calls=[{"tag":"active-close-pause","at":2}]
        if not touch:calls.append({"tag":"active-open-mute","at":2})
        all_rows=[opened,closed,blur,row("close-after-blur","paper-close"),photo,
                  row("open-before-active-pause","paper-open"),paused]+([] if touch else [mute])
        record("DETAIL ",{"touch":touch,"actualOrdinaryMapAndPhoto":True,"syntheticBlurNotGenuine":True,
                           "open":opened,"close":closed,"blur":blur,"photo":photo,"muteResult":mute,
                           "pausedSource":paused,"silenceCalls":calls,"mediaRequests":0,"errors":[],"allRows":all_rows})
        record("PASS ",{"touch":touch,"openDisconnect":1,"closeDisconnect":1,"paperBlurStops":1,
                        "paperBlurDisconnect":1,"photoDisconnect":1,"muteStops":None if touch else 1,
                        "pauseStops":paused["stops"],"silenceCallCount":len(calls),"mediaRequests":0,"errors":[]})
    policy()
    open_suite("rain");policy()
    names=["dry-step","dry-landing","rain-step","rain-landing"]
    counts={name:[2760 if name.endswith("landing") else 5040] for name in names}
    groups={name:[{"count":n,"peak":.05,"rms":.01,"high":.001,"sign":42} for n in counts[name]] for name in names}
    events=[{"tag":"weather","kind":"ambient","count":count,"rate":24000,"at":1,"mode":"playing"} for count in (23040,28800)]
    for name in names:
        for value in groups[name]:
            events.append({"tag":name,"kind":"contact","count":value["count"],"rate":24000,"at":2,"mode":"playing",
                           "peak":value["peak"],"rms":value["rms"],"differenceEnergy":value["high"],"first":1,"last":100,"sign":value["sign"]})
    record("DETAIL ",{"ordinaryRealUi":True,"clearProof":True,"rainProof":True,"mediaRequests":0,"errors":[],"contactGroups":groups,"events":events})
    lines.extend(json.dumps({"clear":True,"rain":True,"contactCounts":counts,"mediaRequests":0,"errors":[]},indent=2).splitlines())
    lines.append(audit.TERMINAL)
    return "\n".join(lines)+"\n"


def invoke(path,*args):
    output=StringIO()
    with contextlib.redirect_stdout(output):
        code=audit.main([str(path),*map(str,args)])
    return code,json.loads(output.getvalue())


class EvidenceAudit(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory(prefix="ordinary-qa-log-fixture-")
        self.root=Path(self.tmp.name)
        self.log=self.root/"ordinary.log"
        self.complete=synthetic_log()
        self.log.write_text(self.complete,encoding="utf-8")

    def tearDown(self):
        self.tmp.cleanup()

    def rejected(self,text):
        self.log.write_text(text,encoding="utf-8")
        code,report=invoke(self.log,"--wasm-sha256",HASH)
        self.assertEqual(code,1)
        self.assertIs(report["ok"],False)
        self.assertIs(report["execution_or_approval_attestation"],False)
        self.assertNotIn(str(self.root),json.dumps(report))

    def test_1_exact_suite_sequence_and_terminal(self):
        before=self.log.read_bytes(),self.log.stat().st_mtime_ns
        code,result=invoke(self.log,"--wasm-sha256",HASH)
        self.assertEqual(code,0)
        self.assertEqual(result["suites"],audit.SUITES)
        self.assertIs(result["execution_or_approval_attestation"],False)
        self.assertEqual(before,(self.log.read_bytes(),self.log.stat().st_mtime_ns))
        for bad in (self.complete.replace(audit.TERMINAL,""),
                    self.complete.split("=== Ordinary menu ===")[0],
                    self.complete+self.complete,
                    self.complete.replace("=== Ordinary photo ===","=== Ordinary ambient ===",1),
                    self.complete+"unrecognized trailing line\n"):
            self.rejected(bad)

    def test_2_expected_asset_identity_and_manifest(self):
        manifest={"schema":1,"kind":"ordinary-flat-local-preview","files":[
            {"name":name,"size":1,"sha256":HASH} for name in sorted(REQUIRED)],
            "startup":{},"wasm_framing":{}}
        manifest["bundle_sha256"]=bundle_digest(manifest)
        p=self.root/"expected.json";p.write_text(json.dumps(manifest),encoding="utf-8")
        self.assertEqual(invoke(self.log,"--preview-manifest",p)[0],0)
        self.rejected(self.complete.replace("Preview WASM SHA256 "+HASH,"Preview WASM SHA256 "+"b"*64,1))
        self.log.write_text(self.complete,encoding="utf-8")
        code,_=invoke(self.log,"--wasm-sha256","b"*64);self.assertEqual(code,1)
        manifest["bundle_sha256"]="0"*64;p.write_text(json.dumps(manifest),encoding="utf-8")
        self.assertEqual(invoke(self.log,"--preview-manifest",p)[0],1)

    def test_3_recorded_media_errors_and_blocked_attempt_counts(self):
        code,result=invoke(self.log,"--wasm-sha256",HASH)
        self.assertEqual(code,0)
        self.assertEqual(result["request_policy"],{"recorded_media_requests":0,"foreign_attempts_blocked":5,"local_requests":35})
        self.rejected(self.complete.replace('"media":0','"media":1',1))
        self.rejected(self.complete.replace('"foreign":1','"foreign":-1',1))
        self.rejected(self.complete.replace('"errors":[]','"errors":["synthetic failure"]',1))
        self.rejected(self.complete.replace('"blockedAudio":0','"blockedAudio":1',1))

    def test_4_profile_proof_and_synthetic_genuine_distinction(self):
        lines=self.complete.splitlines()
        photo=lines.index("=== Ordinary photo ===")
        detail=next(i for i in range(photo+1,len(lines)) if lines[i].startswith("DETAIL "))
        self.rejected("\n".join(lines[:detail]+lines[detail+1:])+"\n")
        self.rejected(self.complete.replace('"matched":true','"matched":false',1))
        self.rejected(self.complete.replace('"genuineFocusLost":false','"genuineFocusLost":true',1))
        self.rejected(self.complete.replace('"normalMenuAndMapHit":true','"normalMenuAndMapHit":false',1))
        self.log.write_text(self.complete,encoding="utf-8")
        code,result=invoke(self.log,"--wasm-sha256",HASH)
        self.assertEqual(code,0)
        self.assertEqual(result["coverage"]["ambient"]["genuine_tab_focus_observed_profiles"],0)
        self.assertEqual(result["coverage"]["ambient"]["synthetic_event_profiles"],2)
        self.assertEqual(result["coverage"]["paper"]["actual_active_pause_stops"],1)

    def test_5_strict_json_privacy_and_bounded_log(self):
        self.rejected(self.complete.replace('{"media":0','{"media":0,"media":0',1))
        self.rejected(self.complete.replace('"bytes":518400','"bytes":518400,"unknown":true',1))
        self.rejected(self.complete.replace('"peak":0.02','"peak":NaN',1))
        self.rejected("x"*(audit.LOG_LIMIT+1))
        self.log.write_text(self.complete,encoding="utf-8")
        invoked=subprocess.run([sys.executable,"-B",str(Path(audit.__file__).resolve()),str(self.log),
                                "--wasm-sha256",HASH],capture_output=True,text=True)
        self.assertEqual(invoked.returncode,0)
        self.assertEqual(invoked.stderr,"")
        value=json.loads(invoked.stdout)
        self.assertNotIn(str(self.root),invoked.stdout)
        self.assertNotIn("DETAIL",invoked.stdout)
        self.assertIs(value["log_consistency_only"],True)


if __name__=="__main__":
    unittest.main()
