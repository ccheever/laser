"""Compare the box predicate and its two independently sized scratch loans."""

COLUMNS=("nodes","bindings","events","code","spans","text")

def test_lines(i,r,literal):
    lines=[f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel"]
    for k in COLUMNS:
        lines.append(f"\tlet {k}={literal(r[k])}")
    for k in ("fields","skip"):
        count=len(r[k])
        blob=b"".join(x.to_bytes(4,"little") for x in r[k])
        lines.extend([f"\tvar {k}_buf: FixedArray[u32, {max(count,1)}]=fixed_new()",
                      f"\tif not at_test_words(raw: {literal(blob.hex())}, edit words: {k}_buf.as_mut_slice()): return false",
                      f"\tlet {k}={k}_buf.as_slice().take({count})"])
    n=len(r["code"])//2
    lines.extend([f"\tvar wire: FixedArray[u32, {4*n+1}]=fixed_new()",
                  f"\tvar stack: FixedArray[u8, {n+1}]=fixed_new()",
                  f"\twire[{4*n}]=99",f"\tstack[{n}]=88",
                  "\tlet result=at_selection_uses_box_transforms(nodes:, bindings:, events:, pool: code, spans:, text:, fields:, skip:, edit code: wire.as_mut_slice(), edit stack: stack.as_mut_slice())",
                  f"\treturn result=={int(r['transforms'])} and wire[{4*n}]==99 and stack[{n}]==88\n"])
    return "\n".join(lines)

def comparison(r):
    lines=["{"]
    for k in COLUMNS:
        lit="".join("\\x"+r[k][i:i+2] for i in range(0,len(r[k]),2))
        lines.append(f'LaserSliceU8 {k}={{(const uint8_t*)"{lit}",{len(r[k])//2}}};')
    for k in ("fields","skip"):
        words=",".join(f"{x}u" for x in r[k]) or "0"
        lines.extend([f"static const uint32_t {k}_buf[]={{{words}}};",
                      f"LaserSliceU32 {k}={{{k}_buf,{len(r[k])}}};"])
    n=len(r["code"])//2
    lines.extend([f"uint32_t wire[{4*n+1}];uint8_t stk[{n+1}];",
                  "memset(wire,97,sizeof(wire));memset(stk,88,sizeof(stk));"])
    for a,b,result in [(max(0,4*n-1),n,2),(4*n,max(0,n-1),2),(4*n,n,int(r["transforms"]))]:
        if not n and result==2:continue
        lines.append(f"if(laser_at_selection_uses_box_transforms(nodes,bindings,events,code,spans,text,fields,skip,"
                     f"(LaserMutSliceU32){{wire,{a}}},(LaserMutSliceU8){{stk,{b}}},&id)||id!={result}||wire[{a}]!=0x61616161||stk[{b}]!=88)return 1;")
    return lines+["}"]
