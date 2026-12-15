"""Exercise the complete indexed model with the provider's own frozen view of clips."""
import struct

def check_indexed():
    source=joined(here,"indexed.modules")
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
    from model_tests import model_tests
    tests,names,cases=model_tests(source,vectors)
    run(laser,"build",path,"--release","--lean","--target=native64","--emit-abi","indexed-abi")
    run(os.environ.get("CC","clang"),"-O3","-std=c11","-ffp-contract=off","-c","indexed-abi/indexed_port.c","-o","indexed.o")
    os.environ["MODEL_ABI"]=str(out/"indexed-abi/indexed_port.rs")
    small=re.search(r'let small=b"([^"]+)"',tests)[1]
    (out/"small-model.bin").write_bytes(bytes.fromhex(small.replace("\\x","")))
    rustc("indexed_generated.rs","generated-model","-C","link-arg="+str(out/"indexed.o"))
    total,valid=map(int,run(out/"generated-model").stdout.split())
    assert total>=1_000_000
    evidence["model_reader"]=dict(seed="d133f00d",inputs=total,accepted=valid)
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
