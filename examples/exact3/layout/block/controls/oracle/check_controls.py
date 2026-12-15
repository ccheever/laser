from packets import *
from build_controls import source
import sys
name="controls"
fixture=Path("controls/oracle/stock.bin.xz")
def program():return source()+Path("controls/oracle/test.lsrk").read_text()
def main(mode):
    if mode=="million":
        from million import check_million
        check_million()
    elif mode=="capture":
        counts,data=record(name)
        raw,stats=collect(data,16)
        print(counts,stats["operations"],stats["observed"],len(raw))
        fixture.write_bytes(lzma.compress(raw))
    elif mode=="mutate":
        print(wasm(name,program(),lzma.decompress(fixture.read_bytes()),16))
    elif mode=="replay":
        print(replay(name,program(),lzma.decompress(fixture.read_bytes()),16))
    else:check()

changes={'button sizing': ['r[2]!=LA_LEAF_SIZING_INTRINSIC and r[2]!=LA_LEAF_SIZING_BUTTON',
                   'r[2]!=LA_LEAF_SIZING_INTRINSIC or r[2]!=LA_LEAF_SIZING_BUTTON'],
 'anonymous centering': ['d[1]=LA_ALIGN_CONTENT_CENTER', 'd[1]=0'],
 'flex label': ['display!=LA_DISPLAY_INLINE_FLEX and display!=LA_DISPLAY_INLINE_GRID',
                'display==LA_DISPLAY_INLINE_FLEX and display!=LA_DISPLAY_INLINE_GRID'],
 'button fits': ['r[3]==LA_FLOAT_SIDE_NONE and not lb_positioned(position: r[4])',
                 'r[3]!=LA_FLOAT_SIDE_NONE and not lb_positioned(position: r[4])'],
 'measuring pass': ['r[2]!=0 and r[3]==0 and r[4]==0 and r[5]!=0', 'r[2]!=0 and r[3]==0 and r[4]!=0 and r[5]!=0'],
 'one width': ['if r[4]>1: min=as_i32(r[6])', 'if r[4]>0: min=as_i32(r[6])'],
 'fitted minimum': ['lb_max(a: min,b: lb_min', 'lb_min(a: min,b: lb_min'],
 'exact offer': ['as_i32(r[4])>as_i32(r[3])', 'as_i32(r[4])>=as_i32(r[3])'],
 'baseline': ['lu_sub(a: edge,b: as_i32(r[9]))', 'lu_add(a: edge,b: as_i32(r[9]))'],
 'check once': ['if r[2]!=0: d[0]=2', 'if r[2]==0: d[0]=2'],
 'label-free': ['d[0]=lb_ct_bit(v: r[1]!=0 or r[2]!=0)', 'd[0]=lb_ct_bit(v: r[1]!=0 and r[2]!=0)'],
 'relative offset': ['(r[7]&0x7fffffff)!=0', '(r[7]&0x7fffffff)==0'],
 'flex parent': ['d[3]=lb_ct_bit(v: lb_ct_items(r[3]))', 'd[3]=lb_ct_bit(v: not lb_ct_items(r[3]))'],
 'first outer': ['if r[21]==0 and r[22]!=0', 'if r[21]!=0 and r[22]!=0'],
 'fixed label': ['r[5]==0 and lb_ct_normal(r[6])', 'r[5]!=0 and lb_ct_normal(r[6])'],
 'compound flow': ['r[8]!=2 and r[9]==0', 'r[8]==2 and r[9]==0'],
 'skip button': ['r[1]==LA_DISPLAY_NONE or r[2]!=0 or lb_ct_label', 'r[1]==LA_DISPLAY_NONE or r[2]==0 or lb_ct_label'],
 'nested label': ['not (block or inner or items)', 'not (block or inner)'],
 'scroll child': ['r[6]!=0 and r[11]==0', 'r[6]!=0 and r[11]!=0'],
 'fixed block': ['if r[1]==2 or r[2]!=0: return 0', 'if r[1]==2 or r[2]==0: return 0'],
 'give size': ['if r[1]!=2 and r[2]!=0:', 'if r[1]==2 and r[2]!=0:'],
 'separate child': ['r[2]!=0 or r[3]!=LA_DISPLAY_BLOCK', 'r[2]==0 or r[3]!=LA_DISPLAY_BLOCK'],
 'anonymous refusal': ['else if r[5]!=0: d[0]=3', 'else if r[5]==0: d[0]=3'],
 'child budget': ['else if r[6]!=0:\n\t\td[0]=4', 'else if r[6]==0:\n\t\td[0]=4'],
 'line decrement': ['hi: r[10])-%1', 'hi: r[10])-%2'],
 'run end': ['as_i64(remaining)<=0 and r[11]==0', 'as_i64(remaining)<0 and r[11]==0'],
 'mixed line': ['r[15]==0 and remaining==0', 'r[15]!=0 and remaining==0'],
 'nested path': ['if r[1]>1:\n\t\td[0]=2', 'if r[1]>=1:\n\t\td[0]=2'],
 'path limits': ['if r[4]==0 or r[5]==0:\n\t\td[0]=3', 'if r[4]==0 and r[5]==0:\n\t\td[0]=3'],
 'fixed path': ['d[2]=as_u32(lu_add(a: as_i32(r[10]),b: size))', 'd[2]=as_u32(lu_sub(a: as_i32(r[10]),b: size))'],
 'leading image': ['r[1]!=1 or r[2]==0 or r[3]!=1', 'r[1]!=1 or r[2]!=0 or r[3]!=1'],
 'image room': ['as_u32(lu_sub(a: right,b: used))', 'as_u32(lu_add(a: right,b: used))'],
 'glyph fit': ['width<=lu_pixels(as_i32(r[5]))', 'width<lu_pixels(as_i32(r[5]))'],
 'nonzero glyph': ['r[2]!=1 or r[3]==0: return false', 'r[2]!=1 or r[3]!=0: return false'],
 'second layout': ['if r[1]!=0 or r[3]==0 or r[4]==1: return 3', 'if r[1]==0 or r[3]==0 or r[4]==1: return 3'],
 'search failure': ['if r[3]==1: return 8', 'if r[3]!=1: return 8'],
 'clamp cut': ['hi: r[3]))>=0: return', 'hi: r[3]))>0: return'],
 'atomic refusal': ['r[5]==2 or as_i32(r[6])<=0', 'r[5]==2 or as_i32(r[6])>=0'],
 'ellipsis revision': ['env<<29', 'env<<28'],
 'size bounds': ['lb_max(a: as_i32(r[4]),b: lb_min(a: edge', 'lb_min(a: as_i32(r[4]),b: lb_min(a: edge'],
 'retire pass': ['if r[1]==3: dst[0]=2', 'if r[1]==2: dst[0]=2'],
 'batch limit': ['d[1]=64\n', 'd[1]=63\n'],
 'grow table': ['if live>=words/4:', 'if live>words/4:'],
 'compact table': ['if writes>=words/4: return words', 'if writes>words/4: return words'],
 'forgotten size': ['op==2 and (reply>>32)==1', 'op==2 and (reply>>32)==0'],
 'migrate value': ['value: as_u32(meta)', 'value: as_u32(meta)+%1']}
def check():
    from run import compiler_pin,commands
    from controls_integration import bypass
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
    result,link=native(name,[["button","button_call"],["button_scope","scope_call"],["clamp","clamp_call"],["clamp","visit"],["clamp","migrate"]],counts,extra)
    result["rung2"]=stats
    details=result["rung3"]
    cases={}
    parts=re.split(rb"(?m)^test ([\w:]+) \.\.\. ",(tmp/"parity-block.log").read_bytes())
    for test,log in zip(parts[1::2],parts[2::2]):
        calls=Counter(x.decode() for x in re.findall(rb"lb-controls (\w+)",log))
        if calls:cases[test.decode()]=dict(calls)
    assigned_cases={}
    for filename in ["src/button_scope.rs","tests/features/button_content.rs","tests/features/line_clamp.rs"]:
        import os
        code=(Path(os.environ["RUST_TREE"])/"layout/block"/filename).read_text()
        names=re.findall(r"#\[test\]\s*(?:#\[cfg\(debug_assertions\)\]\s*)?fn (\w+)",code)
        assert names
        for n in names:
            k,=[k for k in cases if k.split("::")[-1]==n]
            assert stats["by_case"][k]
            if "line_clamp" in filename:assert cases[k]["clamp_call"]
            elif "button_scope" in filename:assert cases[k]["scope_call"]
            else:assert cases[k]["button_call"]
            assigned_cases[k]=cases[k]
    details["assigned"]=assigned_cases
    details["cases"]=cases
    details["bypasses"]=refuse(link,bypass)
    from million import check_million
    check_million()
    million=json.loads(Path(name,"million.json").read_text())
    assert million["combined"]==result["rung1"]["sha256"]
    details["million"]=million["results"]
    assert compiler_pin()==pin
    result["commands"]=commands
    target.write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
    print("Wrote",target)
if __name__=="__main__":main(sys.argv[1] if len(sys.argv)>1 else "check")
