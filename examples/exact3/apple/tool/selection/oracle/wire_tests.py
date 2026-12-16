"""Exercise the byte entry point independently of the typed column adapter."""

def registry_frame(r):
    header=r["wire_header"].encode()
    return len(header).to_bytes(4,"little")+header+r["wire_swift"].encode()


def test_lines(i,r,literal):
    cap=max(11,r["capacity"])
    size=r["scratch"]
    lines=[f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel",
           f"\tlet data={literal(r['wire'])}",
           f"\tvar scratch: FixedArray[u32, {size}]=fixed_new()",
           f"\tvar dst: FixedArray[u64, {cap}]=fixed_new()",
           "\tdst[0]=47",
           "\tdst[9]=67",
           "\tif at_selection_wire_sources(data:, edit work: scratch.as_mut_slice(), edit dst: dst.as_mut_slice().take_mut(8))!=PLAN_INVALID or dst[0]!=47: return false",
           "\tlet minimum=at_selection_wire_sources(data:, edit work: scratch.as_mut_slice(), edit dst: dst.as_mut_slice().take_mut(9))",
           "\tif minimum==PLAN_INVALID or dst[9]!=67: return false",
           "\tlet tag=at_selection_wire_sources(data:, edit work: scratch.as_mut_slice(), edit dst: dst.as_mut_slice())"]
    if "sources" in r:
        lines.append(f"\tif tag!=0 or dst[0]!={len(r['sources'])}: return false")
        for j,name in enumerate(r["sources"],1):
            lines.append(f"\tif (dst[{j}]>>32)!={len(name.encode())} or not data.eq_at(as_u32(dst[{j}]),{literal(name.encode().hex())}): return false")
        span=max(r["span_bytes"],1)
        lines.extend([f"\tvar packed: FixedArray[u8, {span}]=fixed_new()",
                      "\tlet status=at_selection_wire_links(data:, edit work: scratch.as_mut_slice(), edit packed: packed.as_mut_slice(), edit dst: dst.as_mut_slice())",
                      "\tif status!=0: return false"])
        for j,value in enumerate(r["links"]):
            lines.append(f"\tif dst[{j}]!={value}: return false")
        frame=registry_frame(r)
        lines.extend([f"\tvar frame: FixedArray[u8, {len(frame)}]=fixed_new()",
                      "\tlet written=at_selection_wire_registry(data:, edit work: scratch.as_mut_slice(), edit packed: packed.as_mut_slice(), edit output: frame.as_mut_slice(), edit dst: dst.as_mut_slice())",
                      f"\tif written!=0 or dst[0]!={len(frame)} or dst[1]!={int(r['wire_router'])}: return false",
                      f"\treturn frame.as_slice().eq_at(0,{literal(frame.hex())})\n"])
    else:
        b=r["diagnostic"].encode()
        lines.extend(["\tvar packed: FixedArray[u8, 1]=fixed_new()",
                      "\tvar links: FixedArray[u64, 11]=fixed_new()",
                      "\tlet status=at_selection_wire_links(data:, edit work: scratch.as_mut_slice(), edit packed: packed.as_mut_slice(), edit dst: links.as_mut_slice())",
                      "\tif status!=tag: return false",
                      "\tfor j in 0..<9:",
                      "\t\tif dst[j]!=links[j]: return false",
                      "\tvar frame: FixedArray[u8, 1]=fixed_new()",
                      "\tlet written=at_selection_wire_registry(data:, edit work: scratch.as_mut_slice(), edit packed: packed.as_mut_slice(), edit output: frame.as_mut_slice(), edit dst: links.as_mut_slice())",
                      "\tif written!=tag: return false",
                      "\tfor j in 0..<9:",
                      "\t\tif dst[j]!=links[j]: return false",
                      "\tif tag==0 or tag==PLAN_NONE: return false",
                      f"\tvar error: FixedArray[u8, {len(b)}]=fixed_new()",
                      "\tlet n=at_selection_wire_diagnostic(data:, tag:, detail: dst.as_slice(), edit output: error.as_mut_slice())",
                      f"\treturn n=={len(b)} and error.as_slice().eq_at(0,{literal(b.hex())})\n"])
    return "\n".join(lines)

def comparison(r):
    def lit(b):
        return '"'+''.join(f'\\x{v:02x}' for v in b)+'"'
    cap=max(11,r["capacity"])
    size=r["scratch"]
    data=bytes.fromhex(r["wire"])
    lines=["{",f"LaserSliceU8 data={{(const uint8_t*){lit(data)},{len(data)}}};",
           f"uint32_t temp[{size+1}],tag;uint64_t dst[{cap+1}];",
           f"temp[{size}]=31;dst[{cap}]=33;"]
    def call(n,rows):
        return f"laser_at_selection_wire_sources(data,(LaserMutSliceU32){{temp,{n}}},(LaserMutSliceU64){{dst,{rows}}},&tag)"
    lines.append(f"dst[0]=47;dst[9]=67;if({call(size,8)}||tag!=37||dst[0]!=47)return 1;")
    lines.append(f"if({call(size,9)}||tag==37||dst[9]!=67)return 1;")
    if "sources" in r:
        lines.append(f"if({call(0,cap)}||tag!=UINT32_MAX||!dst[0]||dst[0]>{size})return 1;")
        if r["capacity"]>9:
            lines.append(f"if({call(size,r['capacity']-1)}||tag!=UINT32_MAX||dst[1]!={r['capacity']})return 1;")
    lines.append(f"if({call(size,cap)}||temp[{size}]!=31||dst[{cap}]!=33)return 1;")
    if "sources" in r:
        lines.append(f"if(tag||dst[0]!={len(r['sources'])})return 1;")
        for j,name in enumerate(r["sources"],1):
            b=name.encode()
            lines.append(f"if((dst[{j}]>>32)!={len(b)}||(uint32_t)dst[{j}]>data.len-{len(b)}||memcmp(data.ptr+(uint32_t)dst[{j}],{lit(b)},{len(b)}))return 1;")
    else:
        b=r["diagnostic"].encode()
        n=len(b)
        lines.append(f"uint8_t message[{n+1}]={{67}};message[{n}]=73;uint32_t bytes;")
        def show(tag,detail,count):
            return f"laser_at_selection_wire_diagnostic(data,{tag},(LaserSliceU64){{dst,{detail}}},(LaserMutSliceU8){{message,{count}}},&bytes)"
        for code,detail in [('0',cap),('36',cap),('tag',8)]:
            lines.append(f"if({show(code,detail,n)}||bytes!=UINT32_MAX)return 1;")
        lines.extend([f"if(!tag||{show('tag',cap,n-1)}||bytes!={n}||message[0]!=67)return 1;",
                      f"if({show('tag',cap,n)}||bytes!={n}||message[{n}]!=73||memcmp(message,{lit(b)},{n}))return 1;"])
    span=r.get("span_bytes",0)
    lines.extend([f"uint8_t packed[{span+1}];uint64_t answer[12];",
                  f"packed[{span}]=93;answer[11]=55;uint32_t status;"])
    def links(n,b,out):
        return f"laser_at_selection_wire_links(data,(LaserMutSliceU32){{temp,{n}}},(LaserMutSliceU8){{packed,{b}}},(LaserMutSliceU64){{answer,{out}}},&status)"
    lines.append(f"if({links(size,span,10)}||status!=37)return 1;")
    if "links" in r:
        lines.append(f"if({links(0,0,11)}||status!=UINT32_MAX||!answer[0]||answer[0]>{size})return 1;")
        if span:
            lines.append(f"if({links(size,span-1,11)}||status!=UINT32_MAX||answer[1]!={span})return 1;")
    lines.append(f"if({links(size,span,11)}||status!=tag||answer[11]!=55||packed[{span}]!=93||temp[{size}]!=31)return 1;")
    if "links" in r:
        for i,v in enumerate(r["links"]):
            lines.append(f"if(answer[{i}]!={v})return 1;")
    else:
        lines.append("if(memcmp(answer,dst,9*sizeof(uint64_t)))return 1;")
    frame=registry_frame(r) if "links" in r else b""
    length=len(frame)
    lines.append(f"uint8_t frame[{length+1}]={{91}};frame[{length}]=97;")
    def registry(n,b,z,out):
        return f"laser_at_selection_wire_registry(data,(LaserMutSliceU32){{temp,{n}}},(LaserMutSliceU8){{packed,{b}}},(LaserMutSliceU8){{frame,{z}}},(LaserMutSliceU64){{answer,{out}}},&status)"
    lines.append(f"if({registry(size,span,length,10)}||status!=37)return 1;")
    if length:
        lines.append(f"if({registry(0,0,0,11)}||status!=UINT32_MAX||!answer[0]||answer[0]>{size})return 1;")
        if span:
            lines.append(f"if({registry(size,span-1,0,11)}||status!=UINT32_MAX||answer[1]!={span})return 1;")
        lines.append(f"if({registry(size,span,length-1,11)}||status!=UINT32_MAX-1||answer[0]!={length}||frame[0]!=91)return 1;")
    lines.append(f"if({registry(size,span,length,11)}||status!=tag||frame[{length}]!=97||answer[11]!=55||packed[{span}]!=93||temp[{size}]!=31)return 1;")
    if length:
        lines.append(f"if(answer[0]!={length}||answer[1]!={int(r['wire_router'])}||memcmp(frame,{lit(frame)},{length}))return 1;")
    else:
        lines.append("if(memcmp(answer,dst,9*sizeof(uint64_t)))return 1;")
    return lines+["}"]
