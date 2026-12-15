"""Replay work decisions on generated frames and reproduce the real shader gate."""
import json,os,platform,re,shutil,sys
from pathlib import Path
here=Path.cwd()
sys.path.insert(0,str(here.parent/"oracle"))
os.chdir(here.parent/"commands")
import group as g
s=g.S
ws=s/"gpu"
if ws.exists():shutil.rmtree(ws)
shutil.copytree(g.rust/"gpu",ws,ignore=shutil.ignore_patterns(".git","target"))
data=dict(compiler=os.environ["K_PIN"],exact3=os.environ["EXACT3_PIN"],host=platform.system()+" "+platform.machine(),
          rustc=g.run(["rustc","--version"],"rustc").strip(),owner="commands")
data["lean"],_=g.build()
src=ws/"vulkan/src"
enc=(src/"encode.rs").read_text()
borrow=(src/"ffi/borrowed.rs").read_text()
(src/"gv_work.rs").write_text((here/"oracle/frames.in").read_text()+enc[enc.index("pub(super) enum Work"):enc.index("/// Returns a valid 16-byte")]+borrow[borrow.index("fn check_presentation"):borrow.index("impl Target {")])
(ws/"vulkan/tests/gv_corpus.rs").write_text(Path("../oracle/compare.in").read_text()+'''
#[path="support/generated_frames.rs"] mod generated_frames;
#[path="../src/gv_work.rs"] mod work;
''')
out=g.run(["cargo","rustc","--offline","--locked","--release","--manifest-path",ws/"Cargo.toml","-p","exact-gpu-vulkan","--test","gv_corpus","--message-format=json","--","--extern",f"bridge={s}/libbridge.rlib"],"cargo")
binary=next(a["executable"] for a in map(json.loads,out.splitlines()) if a.get("executable") and a["target"]["name"]=="gv_corpus")
args=[binary,"--test-threads=1","--nocapture"]
out=g.run(args,"generated")
counts=list(map(int,re.search(r"generated (\d+) (\d+) (\d+)",out).groups()))
assert min(counts)>0 and "0 failed" in out
data["native"]=dict(zip(["sequences","frames","commands"],counts))
g.run(args,"bypass",(101,),{"GV_BYPASS":"gv_commands_classify"})
assert "differential gv_commands_classify" in (s/"bypass.log").read_text()
g.run(["cargo","check","--offline","--locked","--manifest-path",ws/"Cargo.toml","-p","exact-gpu-vulkan","--features","corpus"],"bake",(0,101))
if g.commands[-1]["exit"]:
    reason="provide the pinned validator with EXACT_SPIRV_VAL"
    assert reason in (s/"bake.log").read_text()
    data["shader_bake"]=dict(blocked=reason)
else:
    data["shader_bake"]=dict(compiled=True)
data["commands"]=g.commands
(here/"evidence.json").write_text(json.dumps(data,indent=2)+"\n")
