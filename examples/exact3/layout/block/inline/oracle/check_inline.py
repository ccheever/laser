from packets import *
from build_inline import source
import sys
name="inline"
fixture=Path("inline/oracle/stock.bin.xz")
def program():return source()+Path("inline/oracle/test.lsrk").read_text()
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

changes={
    "generation":("passed[j*3+1]==generation","passed[j*3+1]!=generation"),
    "met":("d[0]=j+1","d[0]=j"),
    "scan reuse":("held and (not found","held and (found"),
    "next only":("if place and lb_yes(r:,i: 8)","if not place and lb_yes(r:,i: 8)"),
    "sibling":("d[2]=lb_in(r:,i: 9)+1","d[2]=lb_in(r:,i: 9)"),
    "pop":("d[1]=level-1","d[1]=level"),
    "unlinked":("if not linked:","if linked:"),
    "opener":("opener and not is_place","opener and is_place"),
    "start":("d[2]=d[1]+%1","d[2]=d[1]"),
    "reuse":("if d[0]==n: d[1]=1","if d[0]!=n: d[1]=1"),
    "utf8":("end=pos+1024","end=pos+1023"),
    "continuation":("&192)!=128","&192)==128"),
    "nonfinite":("d[0]=12","d[0]=11"),
    "float":("d[0]=7\n\t\tif intrinsic: d[0]=5","d[0]=9\n\t\tif intrinsic: d[0]=5"),
    "orthogonal":("if not lb_yes(r:,i: 10):","if lb_yes(r:,i: 10):"),
    "shrink cap":("a: offer,b: max","a: offer,b: min"),
    "atomic":("d[6]=lb_in(r:,i: 17)+1","d[6]=lb_in(r:,i: 17)"),
    "edges":("if left: skip=3","if not left: skip=3"),
    "culled":("!=LA_POSITION_STATIC: return","==LA_POSITION_STATIC: return"),
    "phase":("d[0]=8\n\t\td[1]","d[0]=4\n\t\td[1]"),
    "tab bits":("d[1]=0x40200000","d[1]=0"),
    "admission":("for j in 3..<9:","for j in 3..<8:"),
    "leading floats":("if lb_in(r:,i: 5)>1:","if lb_in(r:,i: 5)>=1:"),
    "replay":("d[1]=replay-1","d[1]=replay"),
    "commit":("d[2]=d[2]+1","d[2]=d[2]"),
    "finish":("if intrinsic and not minimum:","if intrinsic and minimum:"),
    "indent":("or lb_yes(r:,i: 2)) and lb_yes(r:,i: 3)","or lb_yes(r:,i: 2)) and not lb_yes(r:,i: 3)"),
    "rtl":("if lb_in(r:,i: 1)==LA_DIRECTION_RTL:","if lb_in(r:,i: 1)!=LA_DIRECTION_RTL:"),
    "minimum":("d[0]=as_u32(lb_max(a: width,b: lb_ix(r:,i: 6)))","d[0]=0"),
    "collect":("for i in 1..<6:","for i in 2..<6:"),
    "child":("if at<n: d[1]=1","if at>=n: d[1]=1"),
    "restart":("if children and lb_yes(r:,i: 2)","if not children and lb_yes(r:,i: 2)"),
    "clamp":("lb_in(r:,i: 6)==lb_in(r:,i: 7)","lb_in(r:,i: 6)!=lb_in(r:,i: 7)"),
    "outer":("a: low,b: lb_ix(r:,i: 4)","a: low,b: 0"),
    "credit":("d[1]=b.remaining","d[1]=b.spent"),
}
def check():
    from run import compiler_pin,commands
    from inline_integration import bypass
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
    result,link=native(name,[["inline","issue"],["lookahead","advance_scan"],["geometry","lb_new_metrics"]],counts,extra)
    result["rung2"]=stats
    details=result["rung3"]
    cases={}
    parts=re.split(rb"(?m)^test ([\w:]+) \.\.\. ",(tmp/"parity-block.log").read_bytes())
    for test,log in zip(parts[1::2],parts[2::2]):
        calls=Counter(x.decode() for x in re.findall(rb"lb-inline (\w+)",log))
        if calls:cases[test.decode()]=dict(calls)
    missing={}
    for filename in ["src/place_seed.rs","tests/block_and_ifc.rs","tests/inline_edits.rs","tests/inline_repairs.rs"]:
        import os
        code=(Path(os.environ["RUST_TREE"])/"layout/block"/filename).read_text()
        names=re.findall(r"#\[test\]\s*fn (\w+)",code)
        assert names
        for n in names:
            k,=[k for k in cases if k.split("::")[-1]==n]
            if k in stats["by_case"]:assert sum(v for i,v in cases[k].items() if i!="lb_new_metrics")
            else:
                assert cases[k]["lb_new_metrics"]
                missing[k]=0
    from cold import cold
    if missing:stats["metrics"]=cold(missing,["block_and_ifc","inline_edits","inline_repairs"])
    details["cases"]=cases
    details["bypasses"]=refuse(link,bypass)
    assert compiler_pin()==pin
    result["commands"]=commands
    target.write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
    print("Wrote",target)
if __name__=="__main__":main(sys.argv[1] if len(sys.argv)>1 else "check")
