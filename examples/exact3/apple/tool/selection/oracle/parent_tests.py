"""Check ancestor decisions on the plan's original, unrenumbered edges."""
def test_lines(i,r,literal):
    lines=[f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel"]
    for k in ("nodes","bindings","code","spans","text"):
        lines.append(f"\tlet {k}={literal(r[k])}")
    for k in ("parents","derives"):
        size=len(r[k])
        blob=b"".join(n.to_bytes(4,"little") for n in r[k])
        lines.extend([f"\tvar {k}_buf: FixedArray[u32, {max(1,size)}]=fixed_new()",
                      f"\tif not at_test_words(raw: {literal(blob.hex())}, edit words: {k}_buf.as_mut_slice()): return false",
                      f"\tlet {k}={k}_buf.as_slice().take({size})"])
    def test(fn,args,value):
        lines.append(f"\tif at_selection_{fn}({args})!={str(value).lower()}: return false")
    lines.append(f"\tvar scratch: FixedArray[u32, {len(r['parents'])*2}]=fixed_new()")
    inputs="sites: parents, nodes:"
    test("inline_paragraphs",inputs,r["inline"])
    inputs+=", bindings:"
    test("accessibility_hidden",inputs,r["hidden"])
    strings="pool: code, spans:, text:"
    test("alerts","bindings:, "+strings,r["alerts"])
    out=", edit scratch: scratch.as_mut_slice()"
    test("prompt_fields",inputs+", "+strings+out,int(r["prompt"]))
    test("header_search",inputs+", derives:, "+strings+", router: "+str(r["router"]).lower()+out,int(r["search"]))
    cap=len(r["parents"])+15*(len(r["bindings"])//24)
    lines.append(f"\tvar pin: FixedArray[u32, {cap}]=fixed_new()")
    test("pinned_headers",inputs+", derives:, "+strings+", edit scratch: pin.as_mut_slice()",int(r["pinned"]))
    return "\n".join(lines+["\treturn true\n"])

def comparison(r):
    lines=["{"]
    for k in ("nodes","bindings","code","spans","text"):
        lit="".join("\\x"+r[k][i:i+2] for i in range(0,len(r[k]),2))
        lines.append(f'LaserSliceU8 {k}={{(const uint8_t*)"{lit}",{len(r[k])//2}}};')
    for k in ("parents","derives"):
        words=",".join(f"{i}u" for i in r[k]) or "0"
        lines.extend([f"static const uint32_t {k}_buf[]={{{words}}};",
                      f"LaserSliceU32 {k}={{{k}_buf,{len(r[k])}}};"])
    n=2*len(r["parents"])
    lines.append(f"uint32_t scratch[{n}];LaserMutSliceU32 out={{scratch,{n}}};")
    def test(fn,args,key,dest="got"):
        lines.append(f"if(laser_at_selection_{fn}({args},&{dest})||{dest}!={int(r[key])})return 1;")
    test("inline_paragraphs","parents,nodes","inline")
    test("accessibility_hidden","parents,nodes,bindings","hidden")
    test("alerts","bindings,code,spans,text","alerts")
    test("prompt_fields","parents,nodes,bindings,code,spans,text,out","prompt","id")
    test("header_search",f"parents,nodes,bindings,derives,code,spans,text,{int(r['router'])},out","search","id")
    cap=len(r["parents"])+15*(len(r["bindings"])//24)
    lines.append(f"uint32_t pin[{cap}+1];memset(pin,0x21,sizeof(pin));")
    call="laser_at_selection_pinned_headers(parents,nodes,bindings,derives,code,spans,text,"
    for size in [0,cap-1,cap]:
        result=2 if size<cap else int(r["pinned"])
        lines.append(f"if({call}(LaserMutSliceU32){{pin,{size}}},&id)||id!={result}||pin[{size}]!=0x21212121)return 1;")
    return lines+["}"]
