"""Check constructor, feature set, link selection and registry fragments."""
from roster_tests import c_bytes

def recipe(r):
    ctor=["exact_origin_links_create_flat","exact_origin_links_create_projected",
          "exact_origin_links_create_notebook"].index(r["constructor"])
    feats=[[],["--features","projected-order"],["--features","notebook-write-stamps"]].index(r["features"])
    return ctor+((1+feats)<<8)+([0,8,40][r["mode"]]<<16)

def suffix(r):
    c,swift=[s.encode() for s in r["suffix"]]
    return len(c).to_bytes(4,"little")+c+swift

def test_lines(i,r,literal):
    lines=[f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel"]
    if "opener" in r:
        from link_tests import OPENERS
        flags=f"wall: {str(r['wall']).lower()}, elapsed: {str(r['elapsed']).lower()}"
        out=suffix(r)
        lines.append(f"\tif at_selection_opener({flags})!={OPENERS.index(r['opener'])}: return false")
        expr=f"at_selection_origin_suffix({flags}, edit dst: dst.as_mut_slice())"
    else:
        f,k=r["facts"],r["mode"]
        lines.extend([f"\tif at_selection_origin_kind(facts: {f})!={r['selected']}: return false",
                      f"\tif at_selection_origin_recipe(kind: {k})!={recipe(r)}: return false"])
        out=(r["reason"] or "").encode()
        expr=f"at_selection_origin_check(facts: {f}, kind: {k}, name: {literal(r['name'].encode().hex())}, edit dst: dst.as_mut_slice())"
    n=len(out)
    lines.extend([f"\tvar dst: FixedArray[u8, {n+1}]=fixed_new()",f"\tdst[{n}]=67",
                  f"\tif {expr}!={n}: return false",
                  f"\treturn dst[{n}]==67 and dst.as_slice().eq_at(0,{literal(out.hex())})\n"])
    return "\n".join(lines)

def comparison(r):
    lines=["{"]
    if "opener" in r:
        from link_tests import OPENERS
        args=f"{int(r['wall'])},{int(r['elapsed'])}"
        lines.append(f"if(laser_at_selection_opener({args},&id)||id!={OPENERS.index(r['opener'])})return 1;")
        fn=f"laser_at_selection_origin_suffix({args},"
        out=suffix(r)
        short=-len(out)
    else:
        k,f=r["mode"],r["facts"]
        name=r["name"].encode()
        lines.extend([f"if(laser_at_selection_origin_kind({f},&id)||id!={r['selected']})return 1;",
                      f"if(laser_at_selection_origin_recipe({k},&id)||id!={recipe(r)})return 1;",
                      "if(laser_at_selection_origin_recipe(3,&id)||id!=UINT32_MAX)return 1;",
                      "if(laser_at_selection_origin_check(0,3,empty,(LaserMutSliceU8){0,0},&end)||end!=-2)return 1;"])
        fn=f"laser_at_selection_origin_check({f},{k},(LaserSliceU8){{(const uint8_t*){c_bytes(name)},{len(name)}}},"
        out=(r["reason"] or "").encode()
        short=-1
    n=len(out)
    lines.append(f"uint8_t data[{n+1}];")
    if n:
        lines.append(f"for(uint32_t i=0;i<{n};i++){{data[i]=68;if({fn}(LaserMutSliceU8){{data,i}},&end)||end!={short}||data[i]!=68)return 1;}}")
    lines.extend([f"data[{n}]=68;if({fn}(LaserMutSliceU8){{data,{n}}},&end)||end!={n}||data[{n}]!=68||memcmp(data,{c_bytes(out)},{n}))return 1;","}"])
    return lines
