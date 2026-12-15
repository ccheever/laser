"""Exercise the complete indexed model with the provider's own frozen view of clips."""
import struct

def check_indexed():
    source="\n".join((here/f).read_text() for f in (here/"indexed.modules").read_text().split())
    names=re.findall(r"^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)",source,re.M)
    assert len(names)==len(set(names))
    model=bytes.fromhex((game/"clips/tests/fixtures/indexed.hex").read_text())
    assert len(model)==35955 and "".join(f"\\x{b:02x}" for b in model) in source
    path=out/"indexed_port.lsrk"
    path.write_text(source)
    lean={}
    for target in ("native64","wasm32"):
        j=json.loads(run(laser,"verify",path,"--lean","--target="+target,"--json").stdout)
        assert j["ok"] and j["verification_mode"]=="lean4" and j["lean_certify_ok"]
        lean[target]=dict(approved=j["lean_approved_sites"],residual=j["lean_total_sites"]-j["lean_approved_sites"])
    # The first frame of each mode is independently recoverable from its
    # 64 recorded rotation words. The five totals come from Rust run().
    raw=bytes.fromhex(next(l.split()[2] for l in vectors.splitlines() if l.startswith("indexed ")))
    cases=[]
    first={}
    while raw:
        frames,people,blend,total=struct.unpack_from("<IIIQ",raw)
        cases.append((frames,people,blend,total))
        if frames and people:
            first[blend]=sum(struct.unpack_from("<64I",raw,28))
        size=20+frames*people*264
        assert size<=len(raw)
        raw=raw[size:]
    assert len(cases)==5 and set(first)=={0,1}
    cases.extend((1,1,mode,answer) for mode,answer in sorted(first.items()))
    tests=source
    names=[]
    for i,(frames,people,blend,total) in enumerate(cases):
        name=f"test_gcx_model_{i}"
        names.append("laser_"+name)
        tests+=f"\n@export_abi\npub fn {name}() -> bool:\n\treturn gcx_indexed_frames(frames: {frames}, characters: {people}, blended: {blend})=={total}\n"
    tests+='\n@export_abi\npub fn test_gcx_bad_model() -> bool:\n\treturn gcx_record_frames(record_bytes: b"", frames: 1, characters: 1, blended: 1)==0xffffffffffffffff\n'
    names.append("laser_test_gcx_bad_model")
    names.append("laser_test_gcx_reading")
    tests+="""
@export_abi
pub fn test_gcx_reading() -> bool:
	var s=gcx_reading()
	for i in 1..<7:
		if s.op!=i or s.characters!=64: return false
		if i==1 and (s.frames!=120 or s.blended!=1): return false
		if i==2 and s.digest!=240: return false
		if i==4 and (s.frames!=240 or s.blended!=0): return false
		if i==6 and (s.digest!=960 or s.micros!=5.0): return false
		s=gcx_complete_reading(state: s, received: as_u64(i*240))
	return s.op==0 and gcx_complete_reading(state: s, received: 1).op==0
"""
    check=out/"indexed_tests.lsrk"
    check.write_text(tests)
    log=run(laser,"test",check,"--target=native64").stdout
    assert f"{len(names)}/{len(names)} passed" in log
    run(laser,"build",check,"--lean","--release","--target=wasm32","--wasm-ld-arg","-z","--wasm-ld-arg","stack-size=1048576","-o","suite.wasm")
    run("node",here/"oracle/wasm.mjs",*names)
    rejected=[]
    for name,old,new in [
        ("per_frame","gcx_double(received)/240.0","gcx_double(received)/120.0"),
        ("component","poses[j*10+5]","poses[j*10+4]"),
        ("clock","as_u64(frame%120)<<10","as_u64(frame%120)<<9"),
        ("blend","if blended!=0: n=3","if blended!=0: n=1"),
        ("refused","let refused: u64=0xffffffffffffffff","let refused: u64=0"),
    ]:
        assert source.count(old)==1
        trial=out/("model_"+name+".lsrk")
        trial.write_text(tests.replace(old,new,1))
        result=run(laser,"test",trial,"--target=native64",allow=True)
        assert result.returncode and "FAIL test_gcx_" in result.stdout, (name,result.stdout[-400:])
        rejected.append(name)
    return dict(source_sha256=digest(source.encode()),model_sha256=digest(model),lean=lean,
        three_arm=len(names),wasm=len(names),mutations_rejected=rejected,cases=cases)
evidence["indexed_example"]=check_indexed()
print("Indexed model",evidence["indexed_example"],flush=True)
