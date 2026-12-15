from packets import *
from build_position import source as production,contract
def source():return production()+contract()
import sys
name="position"
fixture=Path("position/oracle/stock.bin.xz")
def main(mode):
    if mode=="capture":
        raw,counts=collect((tmp/"reference-block.log").read_bytes(),32)
        print(counts["operations"])
        fixture.write_bytes(lzma.compress(raw))
    elif mode=="mutate":
        print(wasm(name,source(),lzma.decompress(fixture.read_bytes()),32))
    elif mode=="replay":
        print(replay(name,source(),lzma.decompress(fixture.read_bytes()),32))
    else:check()

changes={
 "inset credit":("if (credit & (1<<i))!=0 and cl>0","if (credit & (1<<i))==0 and cl>0"),
 "fill":("let fill=lb_max(a: 0,b: span)","let fill=lb_min(a: 0,b: span)"),
 "intrinsic limit":("fallback: LU_MAX,calc:)\n\tif high.diagnostic","fallback: 0,calc:)\n\tif high.diagnostic"),
 "diagnostic":("dst[0]=diagnostic\n\telse:","dst[0]=0\n\telse:"),
 "alignment":("if edge==LA_ALIGN_SELF_CENTER: shift=spare/2","if edge==LA_ALIGN_SELF_CENTER: shift=spare/3"),
 "auto margins":("if auto_high and (cb_axis==1 or spare>=0)","if auto_high and (cb_axis==1 and spare>=0)"),
 "static corner":("if not seed: return c","if seed: return c"),
 "shrink":("and (open or align>LA_ALIGN_SELF_STRETCH)","and (open and align>LA_ALIGN_SELF_STRETCH)"),
 "placement":("dst[28]=3","dst[28]=2"),
 "seeded entry":("if e.has_static_rect:\n\t\tif lb_pw","if not e.has_static_rect:\n\t\tif lb_pw"),
 "normalization":("dst[0]=lb_flow_bit(normalized.percent_basis.first.present)","dst[0]=lb_flow_bit(not normalized.percent_basis.first.present)"),
 "containing block":("if not contains or lb_pw","if contains or lb_pw"),
 "clearance":("if not own:\n\t\tfor j","if own:\n\t\tfor j"),
 "scroll":("if scroll.present:\n\t\t\tdst[13]","if not scroll.present:\n\t\t\tdst[13]"),
 "collapse":("let collapsing=not separate","let collapsing=separate"),
 "lines":("dst[28]=1\n\t\tif lb_pw","dst[28]=0\n\t\tif lb_pw"),
 "proof":("dst[27]=LA_HEIGHT_PROOF_DEFINITE","dst[27]=LA_HEIGHT_PROOF_UNPROVED"),
 "release":("if lb_pw(row:,i: 39)!=0: dst[0]=3","if lb_pw(row:,i: 39)==0: dst[0]=3"),
 "forward":("dst[8]=as_u32(flow.static_position.x)","dst[8]=as_u32(flow.static_position.y)"),
}

def check():
    from run import compiler_pin,commands
    from integration import bypass,cold,feature_cases
    target=Path(name,"evidence.json")
    target.unlink(missing_ok=True)
    pin=compiler_pin()
    counts,data=record(name)
    raw,stats=collect(data,32)
    del data
    assert raw==lzma.decompress(fixture.read_bytes())
    stats["recorded_suite"]=counts
    stats.update(validate(name,source(),raw,32,changes))
    extra=Path(name,"oracle/extra.rs").read_text().count("#[test]")
    result,link=native(name,[("positioned","query"),("position","dispatch")],counts,extra)
    result["rung2"]=stats
    details=result["rung3"]
    cases=feature_cases(link)
    details["cases"]=cases
    direct={n for n,c in cases.items() if "box" in c or "frame" in c}
    assert direct<=stats["by_case"].keys()
    other={n:0 for n in cases if n not in direct}
    if other: details["geometry_only"]=cold(other)
    details["bypasses"]=refuse(link,bypass)
    assert compiler_pin()==pin
    result["commands"]=commands
    target.write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
    print("Wrote",target)

if __name__=="__main__":
    main(sys.argv[1] if len(sys.argv)>1 else "check")
