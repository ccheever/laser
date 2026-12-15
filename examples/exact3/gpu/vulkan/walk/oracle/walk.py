"""Use the present owner's K, count only the direct Rust cases of this group."""
import json,os,platform,re,sys
from pathlib import Path
here=Path.cwd()
sys.path.insert(0,str(here.parent/"oracle"))
os.chdir(here.parent/"present")
import group as g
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
data["mutations"]=g.mutate()
data["commands"]=g.commands
(here/"evidence.json").write_text(json.dumps(data,indent=2)+"\n")
