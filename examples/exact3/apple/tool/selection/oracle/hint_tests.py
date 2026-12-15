"""Compare tab, field, paint, selection and cue choices for the native catalogue."""
from roster_tests import c_bytes

COLUMNS=("nodes","bindings","pool","spans","text","tabs")

def test_lines(i,r,literal):
    lines=[f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel"]
    for k in COLUMNS:
        lines.append(f"\tlet {k}={literal(r[k])}")
    flags=[str(r[k]).lower() for k in ("blur","press","native_hints")]
    lines.append(f"\treturn at_selection_native_hints(nodes:, bindings:, pool:, spans:, text:, tabs:, blur: {flags[0]}, press: {flags[1]})=={flags[2]}\n")
    return "\n".join(lines)

def comparison(r):
    lines=["{"]
    for k in COLUMNS:
        raw=bytes.fromhex(r[k])
        lines.append(f"LaserSliceU8 {k}={{(const uint8_t*){c_bytes(raw)},{len(raw)}}};")
    lines.append(f"if(laser_at_selection_native_hints(nodes,bindings,pool,spans,text,tabs,{int(r['blur'])},{int(r['press'])},&got)||got!={int(r['native_hints'])})return 1;")
    # Isolate the second root and the two provider answers. An intervening
    # non-tab route cannot clear the first root or select a catalogue.
    if not r['native_hints']:
        lines.extend(['const uint8_t roots[]={0,1,0,1};',
            'for(uint32_t n=0;n<=4;n++){',
            'if(laser_at_selection_native_hints(nodes,bindings,pool,spans,text,(LaserSliceU8){roots,n},0,0,&got)||got!=(n==4))return 1;}',
            'if(laser_at_selection_native_hints(nodes,bindings,pool,spans,text,tabs,1,0,&got)||!got)return 1;',
            'if(laser_at_selection_native_hints(nodes,bindings,pool,spans,text,tabs,0,1,&got)||!got)return 1;'])
    return lines+["}"]
