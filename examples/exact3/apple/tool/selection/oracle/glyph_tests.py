"""Compare the entire authored vector and glyph-conflict mask in both modes."""

TABLES=("sites","node_parents","boundaries","display_rows")

def test_lines(i,r,literal):
    n=len(r["node_parents"])
    lines=[f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel",
           f"\tlet pool={literal(r['pool'])}",f"\tlet bindings={literal(r['bindings'])}"]
    for k in TABLES:
        count=len(r[k])
        blob=b"".join(x.to_bytes(4,"little") for x in r[k])
        lines.extend([f"\tvar {k}_buf: FixedArray[u32, {max(count,1)}]=fixed_new()",
            f"\tif not at_test_words(raw: {literal(blob.hex())}, edit words: {k}_buf.as_mut_slice()): return false"])
        if k!="display_rows":
            lines.append(f"\tlet {k}={k}_buf.as_slice().take({count})")
    lines.extend([f"\tvar stack: FixedArray[u32, {2*len(r['sites'])}]=fixed_new()",
        f"\tvar ids: FixedArray[u32, {max(1,n)}]=fixed_new()",
        f"\tvar promotions: FixedArray[u32, {len(r['display_rows'])}]=fixed_new()",
        f"\tvar marked: FixedArray[u8, {max(1,n)}]=fixed_new()",
        f"\tvar flags: FixedArray[u8, {n+1}]=fixed_new()",f"\tflags[{n}]=63"])
    for mode,answer in zip(["false","true"],r["glyph"]):
        assert len(answer)==2*n
        lines.extend([f"\tif at_selection_style_scope(sites:, parents: node_parents, boundaries:, pool:, bindings:, tier: {mode}, edit display: display_rows_buf.as_mut_slice(), edit ids: ids.as_mut_slice(), edit stack: stack.as_mut_slice(), edit promotions: promotions.as_mut_slice(), edit marked: marked.as_mut_slice(), edit flags: flags.as_mut_slice())!=0: return false",
                      f"\tif flags[{n}]!=63 or not flags.as_slice().eq_at(0, {literal(answer)}): return false"])
    lines.append("\treturn true\n")
    return "\n".join(lines)

def comparison(r):
    n=len(r["node_parents"])
    d=len(r["display_rows"])
    depth=2*len(r["sites"])
    def lit(v):
        return '"'+''.join('\\x'+v[j:j+2] for j in range(0,len(v),2))+'"'
    lines=["{"]
    for k in ["bindings","pool"]:
        lines.append(f'LaserSliceU8 {k}={{(const uint8_t*){lit(r[k])},{len(r[k])//2}}};')
    for k in TABLES:
        words=",".join(f"{x}u" for x in r[k]) or "0"
        ty="LaserMutSliceU32" if k=="display_rows" else "LaserSliceU32"
        lines.extend([f"static uint32_t {k}_buf[]={{{words}}};",
                      f"{ty} {k}={{{k}_buf,{len(r[k])}}};"])
    lines.extend([f"uint32_t stack[{depth}],ids[{n+1}],promotions[{d+1}];uint8_t marked[{n+1}],flags[{n+1}];",
                  "memset(marked,77,sizeof(marked));memset(flags,88,sizeof(flags));",
                  f"ids[{n}]=123;promotions[{d}]=456;"])
    def call(mode,expect,m=n,cap=n,roots=n,stack=depth,size=d):
        return (f"if(laser_at_selection_style_scope(sites,node_parents,boundaries,pool,bindings,{mode},"
                f"display_rows,(LaserMutSliceU32){{ids,{roots}}},(LaserMutSliceU32){{stack,{stack}}},"
                f"(LaserMutSliceU32){{promotions,{size}}},(LaserMutSliceU8){{marked,{m}}},"
                f"(LaserMutSliceU8){{flags,{cap}}},&id)||id!={expect})return 1;")
    if n:
        lines.extend([call(1,2,m=n-1),call(1,2,m=n+1),call(1,2,cap=n-1),call(1,2,roots=n-1),
                     "node_parents.len--;"+call(1,3)+"node_parents.len++;",
                     "display_rows_buf[1]--;"+call(1,3)+"display_rows_buf[1]++;"])
    if not n:
        lines.append(call(1,0,m=1))
    reserve=r.get("reserve")
    if reserve is not None:
        if reserve:
            lines.append(call(1,2,size=reserve-1))
            lines.append(f"for(uint32_t z=0;z<{d};z++)promotions[z]=3;")
            lines.append(call(1,0,size=reserve))
        elif not any(bytes.fromhex(r['glyph'][1])):
            lines.append(call(1,0,stack=0))
    if any(b&2 for b in bytes.fromhex(r["glyph"][1])):
        lines.append(call(1,2,stack=0))
    for mode in [0,1,0]:
        answer=r["glyph"][mode]
        lines.extend([call(mode,0),f"if(marked[{n}]!=77||flags[{n}]!=88||ids[{n}]!=123||promotions[{d}]!=456||memcmp(flags,{lit(answer)},{n}))return 1;"])
    lines.append("}")
    return lines
