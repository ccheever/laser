"""Resume a verified differential build without repeating the K checks."""
import hashlib, json, os, sys, shlex, subprocess, platform, shutil
from pathlib import Path as P
from integrate import stock, exercise

work=P(os.environ["CARGO_TARGET_DIR"])/"webcss"
built=P(os.environ.get("CSS_BUILD",work))
stage=dict(commands=[],compiler_pin=os.environ["K_PIN"],rust_pin=os.environ["EXACT3_PIN"],
           host=platform.platform(),rustc=subprocess.check_output(["rustc","--version"],text=True).strip())
def run(*args,**kwargs):
    stage["commands"].append(shlex.join(args))
    subprocess.run(args,check=True,**kwargs)

if "stock" in sys.argv:
    stock(work,stage)
    P("reference.json").write_text(json.dumps(stage,indent=2)+"\n")
    sys.exit(int(any(stage["reference-"+k]["exit"] for k in ("scoped","modules"))))
evidence=json.loads(P("evidence.json").read_text())
for key in ("compiler_pin","rust_pin","host","rustc"):
    assert evidence[key]==stage[key],key
assert hashlib.sha256((built/"webcss.lsrk").read_bytes()).hexdigest()==evidence["source_sha256"]
if work!=built:
    for name in ("webcss.rs","webcss.lsrk","libwebcss.a"):
        shutil.copyfile(built/name,work/name)
if P("reference.json").exists():
    reference=json.loads(P("reference.json").read_text())
    assert reference["rust_pin"]==stage["rust_pin"] and reference["rustc"]==stage["rustc"]
    for key in ("reference-scoped","reference-modules"):
        stage[key]=reference[key]
    stage["commands"].extend(reference["commands"])
ok=exercise(work,stage,run,"full" in sys.argv)
evidence["rung3"]=stage
P("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
sys.exit(0 if ok else 1)
