"""Harvest both run_probe calls from the pinned test and replay their argv."""
from pathlib import Path
import os, re

def playback(work,root,source,lit,run):
    original=(root/"apple/tool/tests/haptic_playback.rs").read_text()
    calls=re.findall(r'run_probe\(\s*"([^"]+)",\s*"([^"]+)",\s*&\[([^\]]*)\]',original)
    assert len(calls)==original.count("#[test]")==2
    driver=Path("oracle/probe.lsrk").read_text()
    tests=[]
    for i,(src,target,flags) in enumerate(calls):
        args=re.findall('"([^"]+)"',flags)
        packed="".join(flag+"\0" for flag in args)
        expected="\0".join(["swiftc","-parse-as-library","-warnings-as-errors",*args,
                            f"haptics/{src}.swift",f"tool/tests/haptics/{target}.swift","-o"])
        tests.append(f"""
pub fn test_swift_{i}() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u8, {len(expected)}]=fixed_new()
	let n=at_haptics_probe(source: {lit(src)}, probe: {lit(target)}, flags: {lit(packed)}, edit dst: dst.as_mut_slice())
	return n=={len(expected)} and dst.as_slice().eq_at(0,{lit(expected)})
""")
    joined=source+"\n"+driver+"".join(tests)
    (work/"swift.lsrk").write_text(joined)
    laser=os.environ["LASER"]
    log,row=run([laser,"test","swift.lsrk"],"swift_native")
    assert "3-arm parity" in log and "2/2 passed" in log
    row["passed"]=2
    for name,body in [("swift",joined),("broken",joined.replace("-warnings-as-errors","-wrong",1))]:
        (work/(name+".lsrk")).write_text(body)
        log,row=run([laser,"build",name+".lsrk","--target=wasm32","--lean","--release","-o",name+".wasm"],name+"_build")
        a,b=map(int,re.search(r"LEAN (\d+)/(\d+)",log).groups())
        row.update(approved=a,residual=b-a)
        log,row=run(["node",Path("oracle/wasm.js").resolve(),name+".wasm","2"],name+"_test",work,name=="swift")
        if name=="swift": row["passed"]=2
        else:
            failure=re.search(r"Error: (laser_test_swift_\d+)",log)
            assert failure,log[-500:]
            row.update(mutation="swiftc flags",refused_by=failure[1])
    print("Swift argv replays",len(calls),"and refused flag mutation",flush=True)
