"""Check the complete vector mask and every published promotion string."""

TABLES=("sites","roots","node_parents","boundaries","mask","display_rows")

def shape(r):
    count=len(r["node_parents"])
    bits=bytearray(count)
    for i in r["mask"]: bits[i]=1
    assert r["needs"]==bool(r["promotions"])
    return count,2*len(r["sites"]),3*len(r["promotions"]),bits

def test_lines(i,r,literal):
    n,stack,size,bits=shape(r)
    lines=[f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel",
           f"\tlet pool={literal(r['pool'])}"]
    for k in TABLES:
        count=len(r[k])
        blob=b"".join(x.to_bytes(4,"little") for x in r[k])
        lines.extend([f"\tvar {k}_buf: FixedArray[u32, {max(count,1)}]=fixed_new()",
            f"\tif not at_test_words(raw: {literal(blob.hex())}, edit words: {k}_buf.as_mut_slice()): return false"])
        if k!="display_rows":
            lines.append(f"\tlet {k}={k}_buf.as_slice().take({count})")
    lines.extend([f"\tvar stack: FixedArray[u32, {stack}]=fixed_new()",
        f"\tvar marked: FixedArray[u8, {max(1,n)}]=fixed_new()",
        f"\tvar members: FixedArray[u8, {n+1}]=fixed_new()",
        f"\tmembers[{n}]=63",
        "\tif at_selection_vector_sites(sites:, roots:, parents: node_parents, boundaries:, edit stack: stack.as_mut_slice(), edit marked: marked.as_mut_slice(), edit dst: members.as_mut_slice())!=0: return false",
        f"\tif members[{n}]!=63 or not members.as_slice().eq_at(0, {literal(bits.hex())}): return false",
        f"\tvar dst: FixedArray[u32, {size+1}]=fixed_new()",f"\tdst[{size}]=99"])
    args="skip: mask, pool:, edit rows: display_rows_buf.as_mut_slice(), edit dst: dst.as_mut_slice()"
    lines.append(f"\tif at_selection_tier2_text_promotions({args})!={size}: return false")
    if size:
        lines.append("\tvar text: FixedArray[u8, 128]=fixed_new()")
    for j,(node,prop,why) in enumerate(r["promotions"]):
        lines.append(f"\tif dst[{j*3}]!={node}: return false")
        for k,word in enumerate([prop,why],1):
            data=word.encode()
            lines.extend([f"\tif cp_display_dictionary(id: dst[{3*j+k}], edit dst: text.as_mut_slice())!={len(data)}: return false",
                          f"\tif not text.as_slice().eq_at(0, {literal(data.hex())}): return false"])
    lines.extend([f"\tif at_selection_needs_tier2_text({args})!={int(r['needs'])}: return false",
                  f"\treturn dst[{size}]==99\n"])
    return "\n".join(lines)

def comparison(r):
    n,stack,size,bits=shape(r)
    def lit(v):
        return '"'+''.join('\\x'+v[j:j+2] for j in range(0,len(v),2))+'"'
    lines=["{",f'LaserSliceU8 pool={{(const uint8_t*){lit(r["pool"])},{len(r["pool"])//2}}};']
    for k in TABLES:
        words=",".join(f"{x}u" for x in r[k]) or "0"
        ty="LaserMutSliceU32" if k=="display_rows" else "LaserSliceU32"
        lines.extend([f"static uint32_t {k}_buf[]={{{words}}};",
                      f"{ty} {k}={{{k}_buf,{len(r[k])}}};"])
    lines.extend([f"uint32_t stack[{stack}],out[{size+1}];uint8_t marked[{n+1}],members[{n+1}],label[128];",
                  "memset(marked,77,sizeof(marked));memset(members,88,sizeof(members));"])
    def call(depth,count,cap,expected):
        return (f"if(laser_at_selection_vector_sites(sites,roots,node_parents,boundaries,"
                f"(LaserMutSliceU32){{stack,{depth}}},(LaserMutSliceU8){{marked,{count}}},"
                f"(LaserMutSliceU8){{members,{cap}}},&id)||id!={expected})return 1;")
    if n:
        lines.extend([call(stack,n-1,n,2),call(stack,n,n-1,2),
                      f"node_parents.len--;"+call(stack,n,n,3)+"node_parents.len++;"])
        if r["roots"]:
            lines.extend([f"uint32_t save=roots_buf[0];roots_buf[0]={n};",
                          call(stack,n,n,3),"roots_buf[0]=save;"])
            if any(i<=p<n for i,p in enumerate(r["node_parents"])):
                lines.append(call(0,n,n,2))
    if n and not r["roots"]:
        lines.append(call(0,n,n,0))
    if not n:
        lines.append(call(stack,1,0,0))
        lines.append("roots.len=1;"+call(stack,n,n,3)+"roots.len=0;")
    lines.append(call(stack,n,n,0))
    lines.append(f"if(marked[{n}]!=77||members[{n}]!=88||memcmp(members,{lit(bits.hex())},{n}))return 1;")
    # The projection can be reused. Dirty every skip word on entry
    # and verify that the query changes no other column.
    lines.append(f"uint32_t want[{len(r['display_rows'])}];memcpy(want,display_rows_buf,sizeof(want));")
    lines.append("uint32_t pos=want[0]+3;for(uint32_t j=0;j<want[1];j++){"
                 "want[pos+1]=members[j];display_rows_buf[pos+1]=1-members[j];pos+=3+4*want[pos+2];}")
    lines.append(f"out[{size}]=77;")
    for name,expected in [("tier2_text_promotions",size),("needs_tier2_text",int(r["needs"]))]:
        start=f"if(laser_at_selection_{name}(mask,pool,display_rows,(LaserMutSliceU32){{out,"
        if size:
            result="UINT32_MAX" if name=="tier2_text_promotions" else "2"
            lines.append(f"{start}{size-1}}},&id)||id!={result})return 1;")
        lines.append(f"{start}{size}}},&id)||id!={expected}||out[{size}]!=77)return 1;")
        lines.append("if(memcmp(want,display_rows_buf,sizeof(want)))return 1;")
        if name=="tier2_text_promotions":
            for j,(node,prop,why) in enumerate(r["promotions"]):
                lines.append(f"if(out[{3*j}]!={node})return 1;")
                for k,word in enumerate([prop,why],1):
                    data=word.encode()
                    lines.append(f"if(laser_cp_display_dictionary(out[{3*j+k}],(LaserMutSliceU8){{label,128}},&id)||id!={len(data)}||memcmp(label,{lit(data.hex())},id))return 1;")
    lines.append(f"uint32_t extra[]={{{n}}};LaserSliceU32 missing={{extra,1}};")
    lines.append(f"if(laser_at_selection_tier2_text_promotions(missing,pool,display_rows,(LaserMutSliceU32){{out,{size}}},&id)||id!=UINT32_MAX)return 1;")
    return lines+["}"]
