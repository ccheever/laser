from packets import *
from build_alignment import source
import sys
name="alignment"
fixture=Path("alignment/oracle/stock.bin.xz")
def program():return source()+Path("alignment/oracle/test.lsrk").read_text()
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
    "end":("mode==LA_ALIGN_CONTENT_END","mode!=LA_ALIGN_CONTENT_END"),
    "flex end":("mode==LA_ALIGN_CONTENT_FLEX_END","mode!=LA_ALIGN_CONTENT_FLEX_END"),
    "around":("mode==LA_ALIGN_CONTENT_SPACE_AROUND","mode!=LA_ALIGN_CONTENT_SPACE_AROUND"),
    "center divisor":("SPACE_EVENLY: return 2","SPACE_EVENLY: return 1"),
    "activation":("return divisor!=0","return divisor==0"),
    "negative":("or free<=0: return 0","or free==0: return 0"),
    "child":("d[1]=child+1","d[1]=child"),
    "pending":("d[2]=pending+1","d[2]=pending"),
    "static":("a: lb_ac_unit(r:,i: 7),b: shift","a: 0,b: shift"),
    "containing":("d[5]=as_u32(lu_add(a: lb_ac_unit(r:,i: 8),b: shift))","d[5]=0"),
    "line service":("d[0]=3\n","d[0]=4\n"),
    "line reply":("i: 9)==2: d[0]=4","i: 9)==2: d[0]=3"),
    "first":("a: lb_ac_unit(r:,i: 13),b: shift","a: 0,b: shift"),
    "last":("a: lb_ac_unit(r:,i: 15),b: shift","a: 0,b: shift"),
    "clip":("let top=lb_min(a: lu_add(a: y,b: shift),b: 0)","let top=lu_add(a: y,b: shift)"),
    "height":("d[9]=as_u32(lu_sub(a: bottom,b: top))","d[9]=as_u32(bottom)"),
    "work":("d[11]=1","d[11]=0"),
    "shift sum":("edit c:,shift: lb_ac_unit(r:,i: 9)","edit c:,shift: 0"),
    "reverse":("x: lb_ac_word(r:,i: 15)!=0","x: lb_ac_word(r:,i: 15)==0"),
    "border":("border: lb_ac_sides(r:,i: 17)","border: lb_ac_sides(r:,i: 21)"),
    "gutter":("gutter: lb_ac_sides(r:,i: 21)","gutter: lb_ac_sides(r:,i: 17)"),
    "area":("a: answer.value.overflow,at: 5","a: answer.value.port,at: 5"),
    "container":("if not answer.present: return","if answer.present: return"),
}
def check():
    from run import compiler_pin,commands
    from alignment_integration import bypass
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
    result,link=native(name,[["content_alignment","align"],["../../api/src/scroll","lb_scroll"],["geometry","lb_new_metrics"]],counts,extra)
    result["rung2"]=stats
    details=result["rung3"]
    cases={}
    parts=re.split(rb"(?m)^test ([\w:]+) \.\.\. ",(tmp/"parity-block.log").read_bytes())
    for test,log in zip(parts[1::2],parts[2::2]):
        calls=Counter(x.decode() for x in re.findall(rb"lb-alignment (\w+)",log))
        if calls:cases[test.decode()]=dict(calls)
    missing={}
    for filename in ["src/content_alignment.rs","src/overflow_seed.rs","tests/scroll_containers.rs"]:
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
    if missing:stats["metrics"]=cold(missing,["scroll_containers"])
    details["cases"]=cases
    details["bypasses"]=refuse(link,bypass)
    assert compiler_pin()==pin
    result["commands"]=commands
    target.write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
    print("Wrote",target)
if __name__=="__main__":main(sys.argv[1] if len(sys.argv)>1 else "check")
