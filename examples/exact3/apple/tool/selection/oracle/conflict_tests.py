"""Compare site-local arbitration, including both product modes."""
from transform_tests import COLUMNS
from roster_tests import c_bytes

def test_lines(i,r,literal):
    lines=[f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel"]
    if "gesture_styles" in r:
        lines.extend([f"\tlet want={literal(r['gesture_styles'])}","\tfor x in 0..<256:",
            "\t\tif at_selection_gesture_carried_style(id: x)!=(want[x]!=0): return false",
            "\treturn at_selection_gesture_carried_style(id: PLAN_NONE)==(want[256]!=0)\n"])
        return "\n".join(lines)
    for k in COLUMNS:
        lines.append(f"\tlet {k}={literal(r[k])}")
    f=r["fields"]
    data=b''.join(x.to_bytes(4,"little") for x in f)
    n=len(r['code'])//2
    lines.extend([f"\tvar words: FixedArray[u32, {max(1,len(f))}]=fixed_new()",
                  f"\tif not at_test_words(raw: {literal(data.hex())}, edit words: words.as_mut_slice()): return false",
                  f"\tlet fields=words.as_slice().take({len(f)})",
                  f"\tvar wire: FixedArray[u32, {4*n+1}]=fixed_new()",f"\tvar stack: FixedArray[u8, {n+1}]=fixed_new()",
                  f"\twire[{4*n}]=82",f"\tstack[{n}]=92"])
    for j,cases in enumerate(r["pan_masks"]+[[8,8]]):
        for mode,mask in enumerate(cases):
            lines.append(f"\tif at_selection_pan_conflict(nodes:, bindings:, events:, pool: code, spans:, text:, fields:, i: {j}, canvas: {str(bool(mode)).lower()}, edit code: wire.as_mut_slice(), edit stack: stack.as_mut_slice())!={mask}: return false")
    lines.append(f"\treturn wire[{4*n}]==82 and stack[{n}]==92\n")
    return '\n'.join(lines)

def comparison(r):
    if "gesture_styles" in r:
        return ["{",f"const uint8_t *want=(const uint8_t*){c_bytes(bytes.fromhex(r['gesture_styles']))};",
            "for(uint32_t j=0;j<257;j++)if(laser_at_selection_gesture_carried_style(j==256?UINT32_MAX:j,&got)||got!=want[j])return 1;","}"]
    lines=["{"]
    for k in COLUMNS:
        data=bytes.fromhex(r[k])
        lines.append(f"LaserSliceU8 {k}={{(const uint8_t*){c_bytes(data)},{len(data)}}};")
    f=r["fields"]
    n=len(r['code'])//2
    lines.extend(["static const uint32_t fields[]={"+(",".join(map(str,f)) or "0")+"};",
                  f"uint32_t wire[{4*n+1}];uint8_t stk[{n+1}];"])
    def call(j,mode,mask,a=4*n,b=n):
        lines.append(f"wire[{a}]=82;stk[{b}]=92;if(laser_at_selection_pan_conflict(nodes,bindings,events,code,spans,text,"
                     f"(LaserSliceU32){{fields,{len(f)}}},{j},{mode},(LaserMutSliceU32){{wire,{a}}},(LaserMutSliceU8){{stk,{b}}},&id)"
                     f"||id!={mask}||wire[{a}]!=82||stk[{b}]!=92)return 1;")
    if r["pan_masks"]:
        lines.append("uint32_t full=nodes.len;nodes.len=32;")
        call(0,0,8)
        lines.append("nodes.len=full;")
    if n:
        call(0,0,8,a=4*n-1)
        call(0,0,8,b=n-1)
    for j,cases in enumerate(r["pan_masks"]+[[8,8]]):
        for mode,mask in enumerate(cases):
            call(j,mode,mask)
    return lines+["}"]
