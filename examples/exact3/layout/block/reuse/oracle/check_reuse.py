from packets import *
from build_reuse import source
import sys
name="reuse"
fixture=Path("reuse/oracle/stock.bin.xz")
def program():return source()+Path("reuse/oracle/test.lsrk").read_text()
from packets import record as capture
def hourly(label,link):
    from run import suite
    stats,data=suite(label,"block",link,["--test","end_to_end_reuse_and_receipts"],expect_failure=True,harness=["--ignored"])
    assert b"assertion `left == right` failed: uncached seed 1" in data
    assert stats["failed"]==1
    mismatch=re.search(rb"  left: CanonicalTree .*?\n right: CanonicalTree .*?\n",data)
    assert mismatch
    stats["failure"]=hashlib.sha256(mismatch.group()).hexdigest()
    return stats,data
def record(name):
    counts,data=capture(name)
    n,tail=hourly("reference",tmp/"collector")
    counts["hourly"]=n
    return counts,data+tail
def main(mode):
    if mode=="capture":
        counts,data=record(name)
        raw,stats=collect(data,16)
        print(counts,stats["operations"],stats["observed"],len(raw))
        fixture.write_bytes(lzma.compress(raw))
    elif mode=="mutate":
        print(wasm(name,program(),lzma.decompress(fixture.read_bytes()),16))
    elif mode=="replay":
        print(replay(name,program(),lzma.decompress(fixture.read_bytes()),16))
    else:check()

changes={}
def check():
    from run import compiler_pin,commands
    from reuse_integration import bypass
    target=Path(name,"evidence.json")
    target.unlink(missing_ok=True)
    pin=compiler_pin()
    counts,data=record(name)
    raw,stats=collect(data,16)
    del data
    assert raw==lzma.decompress(fixture.read_bytes())
    stats["recorded_suite"]=counts
    stats.update(validate(name,program(),raw,16,changes))
    extra=Path(name,"oracle/extra.rs").read_text().count("#[test]")
    result,link=native(name,[["resume","reuse"],["geometry","lb_new_metrics"]],counts,extra)
    result["rung2"]=stats
    details=result["rung3"]
    cases={}
    log=(tmp/"parity-block.log").read_bytes()
    details["hourly"],tail=hourly("parity",link)
    assert details["hourly"]["failure"]==counts["hourly"]["failure"]
    assert details["hourly"]["passed"]==counts["hourly"]["passed"]>0
    parts=re.split(rb"(?m)^test ([\w:]+) \.\.\. ",log+tail)
    for test,log in zip(parts[1::2],parts[2::2]):
        calls=Counter(x.decode() for x in re.findall(rb"lb-reuse (\w+)",log))
        if calls:cases[test.decode()]=dict(calls)
    missing={}
    for filename in ["src/resume.rs","tests/wave8.rs","tests/end_to_end_reuse_and_receipts.rs"]:
        import os
        code=(Path(os.environ["RUST_TREE"])/"layout/block"/filename).read_text()
        names=re.findall(r"#\[test\]\s*(?:#\[ignore[^\n]+\s*)?fn (\w+)",code)
        assert names
        for n in names:
            k,=[k for k in cases if k.split("::")[-1]==n]
            if k in stats["by_case"]:assert sum(v for i,v in cases[k].items() if i!="lb_new_metrics")
            else:
                assert cases[k]["lb_new_metrics"]
                missing[k]=0
    from cold import cold
    if missing:stats["metrics"]=cold(missing,["wave8","end_to_end_reuse_and_receipts"])
    details["cases"]=cases
    details["bypasses"]=refuse(link,bypass)
    assert compiler_pin()==pin
    result["commands"]=commands
    target.write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
    print("Wrote",target)
if __name__=="__main__":main(sys.argv[1] if len(sys.argv)>1 else "check")
