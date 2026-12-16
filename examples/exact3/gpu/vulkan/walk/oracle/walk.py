"""Use the present owner's K, count only the direct Rust cases of this group."""
import json,os,platform,re,sys
from pathlib import Path
here=Path.cwd()
sys.path.insert(0,str(here.parent/"oracle"))
os.chdir(here.parent/"present")
bench = sys.argv[1:]==["bench"]
if bench: sys.argv.pop()
import group as g
if bench:
    from walk_bench import benchmark
    benchmark(g,here)
    sys.exit(0)
assert g.mode=="check"
data=dict(compiler=os.environ["K_PIN"],exact3=os.environ["EXACT3_PIN"],host=platform.system()+" "+platform.machine(),
          rustc=g.run(["rustc","--version"],"rustc").strip(),owner="present")
data["lean"],entries=g.build()
data["native"]=g.native(entries)
src=(g.rust/"gpu/vulkan/tests/presentation.rs").read_text()
names=re.findall(r"(?m)^#\[test\]\n(?:#\[.*?\]\n)*fn (\w+)\(",src)
actual=[case for case in data["native"]["cases"] if "::" not in case]
assert names and sorted(names)==sorted(actual),(names,actual)
data["top_level"]=actual
build=(g.S/"cargo.log").read_text()
binary=next(a["executable"] for a in map(json.loads,build.splitlines()) if a.get("executable") and a["target"]["name"]=="gv_present")
case="blocking_presentation_sample"
for entry in ("gv_present_queued","gv_present_extent"):
    log=g.run([binary,"--exact",case,"--test-threads=1","--nocapture"],"control-"+entry,(85,),{"GV_BYPASS":entry,"GV_FATAL_DIFF":"1"})
    assert "differential "+entry in (g.S/("control-"+entry+".log")).read_text()
data["replay"]=g.replay(entries)
import fault_run
# The shared checker defaults to another group's scratch tree. Match
# the verified history against this invocation's own generated tests.
files=fault_run.original("present","present",g.S)
key="present/present"
saved=json.loads(Path("../oracle/previous-sweeps.json").read_text())[key]
if fault_run.historical(key,saved,files):
    data["mutations"]={**saved["results"],"compiler":saved["compiler"],"inputs_sha256":saved["inputs_sha256"]}
else:
    from sweeps import recipe
    files,cmds=recipe("present","present",files)
    result,bad=fault_run.campaign("walk/present","present.lsrk",files,cmds)
    assert not bad,bad
    data["mutations"]=result
from driver import driver
data["driver"]=driver(g,here)
from model import run
data["model"]=run(g,here,os.environ.get("GV_RECORD")=="1")
import integrate
data["portable_overlay"]=integrate.run(g)
data["commands"]=g.commands
(here/"evidence.json").write_text(json.dumps(data,indent=2)+"\n")
