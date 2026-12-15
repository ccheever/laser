from packets import *
from build_lines import source
import sys
name="lines"
fixture=Path("lines/oracle/stock.bin.xz")
def program():return source()+Path("lines/oracle/test.lsrk").read_text()
def main(mode):
    if mode=="capture":
        counts,data=record(name)
        raw,stats=collect(data,32)
        print(counts,stats["operations"],stats["observed"],len(raw))
        fixture.write_bytes(lzma.compress(raw))
    elif mode=="mutate":
        print(wasm(name,program(),lzma.decompress(fixture.read_bytes()),32))
    elif mode=="replay":
        print(replay(name,program(),lzma.decompress(fixture.read_bytes()),32))
    else:check()

changes={
    "phantom":("only or lb_line_w(r:,i: 4)!=0","only or lb_line_w(r:,i: 4)==0"),
    "base":("d[2]=as_u32(baseline)","d[2]=0"),
    "font rounding":("mode: LU_FLOOR)","mode: LU_CEIL)"),
    "glyph offset":("d[0]=as_u32(lb_line_plus(a: lb_line_i(r:,i: 1),b: lb_line_i(r:,i: 4),c: lb_line_i(r:,i: 8)))","d[0]=0"),
    "range":("a: lb_line_i(r:,i: 5),b: y)","a: 0,b: y)"),
    "piece width":("d[14]=as_u32(width)","d[14]=0"),
    "scroll":("d[3]=as_u32(lu_sub(a: end,b: start))","d[3]=0"),
    "cut lower":("if y>=lb_line_i","if y>lb_line_i"),
    "cut upper":("and y<lb_line_i","and y<=lb_line_i"),
    "cut baseline":("d[6]=as_u32(lu_add(a: at,b: lb_line_i(r:,i: 5)))","d[6]=0"),
    "shift range":("if coordinate>glyphs:","if coordinate>=glyphs:"),
    "shift atomic":("if coordinate>glyphs+ranges:","if coordinate>=glyphs+ranges:"),
    "shift cursor":("if coordinate==n:","if coordinate!=n:"),
    "chunk":("LB_LINE_CHUNK: u32=256","LB_LINE_CHUNK: u32=255"),
    "hash work":("LB_LINE_PARTS: u32=256","LB_LINE_PARTS: u32=255"),
    "hash boundary":("if remaining>left:","if remaining>=left:"),
    "range part":("d[2+j]=at-1","d[2+j]=at"),
    "atomic part":("d[4+j]=at-nr-2","d[4+j]=at-nr-1"),
    "glyph hash":("face: data[k+2],source:","face: data[k+3],source:"),
    "record hash":("i in 4..<9: h=la_line_word(h:, x: data[i])","i in 4..<8: h=la_line_word(h:, x: data[i])"),
    "gather":("phase==2 and la_budget_charge","phase==3 and la_budget_charge"),
    "retire":("if lookup!=0: d[2]=1","if lookup==0: d[2]=1"),
    "scan":("pos: scanned,n:,count: 32","pos: scanned,n:,count: 31"),
    "box":("if not tab and not boxes:","if tab and not boxes:"),
    "cursor":("n: end,count: 128","n: end,count: 127"),
    "glyph batch":("n: glyphs,count: 128","n: glyphs,count: 127"),
    "atomic phase":("if atomic==0:","if atomic!=0:"),
    "inline point":("dst[2]=lb_line_w(r: row,i: 7)+1","dst[2]=lb_line_w(r: row,i: 7)"),
    "bidi generation":("and t[p+2]==generation","and t[p+2]!=generation"),
    "placed atomic":("if places[mid]<inline:","if places[mid]<=inline:"),
    "piece extent":("if not empty and not placeholder","if empty and not placeholder"),
}
def check():
    from run import compiler_pin,commands
    from lines_integration import bypass
    target=Path(name,"evidence.json")
    target.unlink(missing_ok=True)
    pin=compiler_pin()
    counts,data=record(name)
    raw,stats=collect(data,32)
    del data
    assert raw==lzma.decompress(fixture.read_bytes())
    stats["recorded_suite"]=counts
    stats.update(validate(name,program(),raw,32,changes))
    extra=Path(name,"oracle/extra.rs").read_text().count("#[test]")
    result,link=native(name,[["line_output","drive"],["geometry","lb_new_metrics"]],counts,extra)
    result["rung2"]=stats
    details=result["rung3"]
    cases={}
    parts=re.split(rb"(?m)^test ([\w:]+) \.\.\. ",(tmp/"parity-block.log").read_bytes())
    for test,log in zip(parts[1::2],parts[2::2]):
        calls=Counter(x.decode() for x in re.findall(rb"lb-lines (\w+)",log))
        if calls:cases[test.decode()]=dict(calls)
    missing={}
    for filename in ["src/line_output.rs","tests/column_edits.rs","tests/column_fresh.rs","tests/column_work.rs","tests/fragmentation.rs"]:
        import os
        code=(Path(os.environ["RUST_TREE"])/"layout/block"/filename).read_text()
        names=re.findall(r"#\[test\]\s*fn (\w+)",code)
        assert names
        for n in names:
            k,=[k for k in cases if k.split("::")[-1]==n]
            if k in stats["by_case"]:assert cases[k]["drive"]
            else:
                assert cases[k]["lb_new_metrics"]
                missing[k]=0
    from cold import cold
    stats["metrics"]=cold(missing,["column_edits","column_fresh","column_work","fragmentation"])
    details["cases"]=cases
    details["bypasses"]=refuse(link,bypass)
    assert compiler_pin()==pin
    result["commands"]=commands
    target.write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
    print("Wrote",target)
if __name__=="__main__":main(sys.argv[1] if len(sys.argv)>1 else "check")
