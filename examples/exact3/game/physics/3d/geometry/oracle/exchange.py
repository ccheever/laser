"""Replay the shared tables in a disposable join without changing the lead's builder."""
from pathlib import Path
import hashlib,re,sys,json
sys.path.insert(0,"oracle")
from check import build,laser,root,evidence,run,wasm_linker
from join import library

def exchange():
    group=Path("geometry")
    probe=(group/"oracle/replay.lsrk").read_text()
    shared=[]
    for name in ("body","geometry","proxy","shape_spans","mesh_view","regions"):
        s=Path("shared",name+".lsrk").read_text()
        shared.append(re.sub(r"(?m)^pub (?=fn [^\n]+Arena\[)","",s))
    for file,fn in (("body","body_loan"),("proxy","proxy")):
        s=Path("shared","check_"+file+".lsrk").read_text()
        ctor=s[s.index("fn "+fn+"("):s.index("pub fn test_")]
        shared.append(ctor.replace("fn "+fn+"(","fn p3_gt_"+fn+"("))
    shared.append((group/"oracle/shared/consumer.lsrk").read_text())
    for marker,check in [
        ("let used=s[2]","if not p3_gt_directory(s.as_slice().take(used)): return 401"),
        ("let local=GMPose(t: p3_gt_vec(d:, i: 18), q:, s: p3_gt_vec(d:, i: 25))","if not p3_gt_resolve(d:, s:, i:, f: frame, pose: local): return 402"),
        ("if best.count==0xffffffff: return 307","\tif not p3_gt_grants(best:, ranks: ranks.as_slice(), axes: axes.as_slice(), count: scan.count): return 403")]:
        assert probe.count(marker)==1
        probe=probe.replace(marker,marker+"\n\t"+check)
    assert probe.count("let travel=p3_capsule_travel(frame: a,")==1
    probe=probe.replace("let travel=p3_capsule_travel(frame: a,", "let travel=p3_gt_motion(f: a,")
    body=library(groups=["rotation","convex","mesh","geometry"],extra=probe)
    code="\n".join([body,*shared,probe])
    (build/"exchange.lsrk").write_text(code)
    wasm_linker()
    run(laser,"build","exchange.lsrk","--lean","--target=wasm32","--release","-o","exchange.wasm")
    vec=group/"oracle/vectors.txt"
    count=int(run("node",root/"oracle/group.mjs","exchange.wasm",vec.resolve(),"p3_probe_geometry"))
    assert count==len(vec.read_text().splitlines())
    evidence.update(sha256=hashlib.sha256(code.encode()).hexdigest(),wasm_vectors=count)
    (group/"exchange.json").write_text(json.dumps(evidence,indent=2)+"\n")
    print("shared exchange",count,flush=True)
if __name__=="__main__": exchange()
