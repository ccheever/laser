"""Compare tab, field, paint, selection and cue choices for the native catalogue."""
from roster_tests import c_bytes

COLUMNS=("nodes","bindings","pool","spans","text","tabs","names")

def test_lines(i,r,literal):
    lines=[f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel"]
    for k in COLUMNS:
        lines.append(f"\tlet {k}={literal(r[k])}")
    work=len(r["bc"])
    values=2*(work+len(r["pool"])//2)+8
    blob=b"".join(x.to_bytes(4,"little") for x in r["bc"])
    lines.extend([f"\tvar bc: FixedArray[u32, {work}]=fixed_new()",
        f"\tif not at_test_words(raw: {literal(blob.hex())}, edit words: bc.as_mut_slice()): return false",
        f"\tvar seen: FixedArray[u32, {work}]=fixed_new()",
        f"\tvar vals: FixedArray[u64, {values}]=fixed_new()",
        "\tlet blur=at_selection_foreground_blur(p: bc.as_slice(), names:, pool:, edit work: seen.as_mut_slice(), edit values: vals.as_mut_slice())",
        f"\tif blur!={int(r['blur'])}: return false"])
    flags=[str(r[k]).lower() for k in ("blur","press","native_hints")]
    lines.append(f"\treturn at_selection_native_hints(nodes:, bindings:, pool:, spans:, text:, tabs:, blur: blur==1, press: {flags[1]})=={flags[2]}\n")
    return "\n".join(lines)

def comparison(r):
    lines=["{"]
    for k in COLUMNS:
        raw=bytes.fromhex(r[k])
        lines.append(f"LaserSliceU8 {k}={{(const uint8_t*){c_bytes(raw)},{len(raw)}}};")
    work=len(r["bc"])
    values=2*(work+len(r["pool"])//2)+8
    lines.append("static const uint32_t bc[]={"+",".join(map(str,r["bc"]))+"};")
    lines.append(f"uint32_t work[{work}];uint64_t values[{values}];")
    def test(ws,vs,want):
        return (f"if(laser_at_selection_foreground_blur((LaserSliceU32){{bc,{work}}},names,pool,"
                f"(LaserMutSliceU32){{work,{ws}}},(LaserMutSliceU64){{values,{vs}}},&id)||id!={want})return 1;")
    lines.extend([test(work-1,values,2),test(work,0,2),test(work,values,int(r["blur"]))])
    lines.append(f"if(laser_at_selection_native_hints(nodes,bindings,pool,spans,text,tabs,id==1,{int(r['press'])},&got)||got!={int(r['native_hints'])})return 1;")
    # Isolate the second root and the two provider answers. An intervening
    # non-tab route cannot clear the first root or select a catalogue.
    if not r['native_hints']:
        lines.extend(['const uint8_t roots[]={0,1,0,1};',
            'for(uint32_t n=0;n<=4;n++){',
            'if(laser_at_selection_native_hints(nodes,bindings,pool,spans,text,(LaserSliceU8){roots,n},0,0,&got)||got!=(n==4))return 1;}',
            'if(laser_at_selection_native_hints(nodes,bindings,pool,spans,text,tabs,1,0,&got)||!got)return 1;',
            'if(laser_at_selection_native_hints(nodes,bindings,pool,spans,text,tabs,0,1,&got)||!got)return 1;'])
    return lines+["}"]

def boundaries():
    # Boundaries next to the binding table can resemble real filter
    # rows. The adjacent action starts at one and spans 133 bytes.
    return r"""
{
    uint32_t p[112]={0},work[112];uint64_t v[400];
    uint8_t code[134]={3,40};
    p[0]=64;p[1]=66;p[64]=0;p[65]=4;
    p[4]=66;p[5]=72;p[6]=92;p[7]=100;
    p[92]=1;p[93]=133;p[94]=0;p[95]=2;
    p[96]=0;p[97]=2;
    LaserSliceU32 view={p,112};
    LaserSliceU8 names={(const uint8_t*)"none",4},pool={code,134};
    LaserMutSliceU32 scratch={work,112}; LaserMutSliceU64 values={v,400};
    if(laser_at_selection_foreground_blur(view,names,pool,scratch,values,&id)||id!=0)return 1;
    /* None is not a string. An incorrect lookup of its zero payload
       would instead find the string spelling 'none' and skip the row. */
    p[72]=1;p[73]=133;p[75]=2;
    if(laser_at_selection_foreground_blur(view,names,pool,scratch,values,&id)||id!=1)return 1;
}
"""
