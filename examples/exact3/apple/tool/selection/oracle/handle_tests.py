"""Check handle names, ancestor ambiguity, event grouping and short loans."""
from roster_tests import c_bytes

COLUMNS=("nodes","bindings","pool","events")

def shape(r):
    raw=bytes.fromhex(r["nodes"])
    words=[]
    for i,name in r["invalid_handles"]:
        words.extend([i,{"heightDragFor":75,"transformDragFor":76}[name]])
    used=sum(int.from_bytes(raw[i:i+4],"little") for i in range(25,len(raw),33))
    return r["sites"][0]*7,used,words

def test_lines(i,r,literal):
    n,used,words=shape(r)
    size=len(words)
    sites=b"".join(x.to_bytes(4,"little") for x in r["sites"])
    lines=[f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel",
        f"\tvar sites: FixedArray[u32, {len(r['sites'])}]=fixed_new()",
        f"\tif not at_test_words(raw: {literal(sites.hex())}, edit words: sites.as_mut_slice()): return false",
        f"\tvar rows: FixedArray[u32, {n+1}]=fixed_new()",
        f"\tvar grouped: FixedArray[u8, {used+1}]=fixed_new()",
        f"\tvar dst: FixedArray[u32, {size+1}]=fixed_new()",
        f"\trows[{n}]=92",f"\tgrouped[{used}]=86",f"\tdst[{size}]=71"]
    for k in COLUMNS:
        lines.append(f"\tlet {k}={literal(r[k])}")
    lines.append(f"\tif at_selection_invalid_handles(sites: sites.as_slice(), nodes:, bindings:, pool:, events:, edit rows: rows.as_mut_slice(), edit grouped: grouped.as_mut_slice(), edit dst: dst.as_mut_slice())!={size}: return false")
    for j,v in enumerate(words):
        lines.append(f"\tif dst[{j}]!={v}: return false")
    lines.append(f"\treturn rows[{n}]==92 and grouped[{used}]==86 and dst[{size}]==71\n")
    return "\n".join(lines)

def comparison(r):
    n,used,words=shape(r)
    size=len(words)
    lines=["{"]
    for k in COLUMNS:
        raw=bytes.fromhex(r[k])
        lines.append(f"LaserSliceU8 {k}={{(const uint8_t*){c_bytes(raw)},{len(raw)}}};")
    lines.extend(["static const uint32_t sites[]={"+",".join(f"{v}u" for v in r["sites"])+"};",
                  f"uint32_t rows[{n+1}],dst[{size+1}];uint8_t grouped[{used+1}];",
                  f"rows[{n}]=92;grouped[{used}]=86;dst[{size}]=71;"])
    def call(expect="UINT32_MAX",count=n,events=used,cap=size):
        return (f"if(laser_at_selection_invalid_handles((LaserSliceU32){{sites,{len(r['sites'])}}},"
                f"nodes,bindings,pool,events,(LaserMutSliceU32){{rows,{count}}},"
                f"(LaserMutSliceU8){{grouped,{events}}},(LaserMutSliceU32){{dst,{cap}}},&id)||id!={expect})return 1;")
    if n:
        lines.extend([call(count=n-1),"nodes.len--;"+call()+"nodes.len++;"])
    if used:
        lines.append(call(events=used-1))
    if size:
        lines.append(call(cap=size-1))
    initial=r.get("preload")
    lines.append(f"for(uint32_t i=0;i<{n};i++)rows[i]={77 if initial is None else initial};")
    lines.append(call(size))
    lines.extend(f"if(dst[{j}]!={v})return 1;" for j,v in enumerate(words))
    lines.append(f"if(rows[{n}]!=92||grouped[{used}]!=86||dst[{size}]!=71)return 1;")
    lines.append("}")
    return lines
