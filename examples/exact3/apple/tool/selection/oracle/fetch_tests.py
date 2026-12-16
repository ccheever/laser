"""Verify the K request/completion protocol and final canvas result."""
from roster_tests import c_bytes

def sequence(r):
    raw=bytes.fromhex(r["payload"])
    op=r["stop"]
    event=r["status"]
    err=r["answer"].get("Err")
    # The request strings are the relative path and argument at the
    # original host boundary. The compiler target never crosses it.
    for j,(tag,word) in enumerate(r["fetch_calls"]):
        yield int(j!=0),b"",tag,word.encode()
    if event==1:
        yield 1,raw,4,b""
        if err is None:
            yield 1,raw,0,b""
        else:
            prefix=err[:err.index(": ")+2]
            yield 2,raw,9,prefix.encode()
    else:
        tag=6 if op==1 else (8 if event==3 else 7)
        yield event,raw,tag,err.encode()

def test_lines(i,r,literal):
    lines=[f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel"]
    if "fetch_calls" in r:
        seq=list(sequence(r))
        n=max(len(want) for _,data,tag,want in seq)
        lines.extend(["\tvar state: FixedArray[u32, 2]=fixed_new()",f"\tvar buf: FixedArray[u8, {n+1}]=fixed_new()",f"\tbuf[{n}]=67"])
        for event,data,tag,want in seq:
            if tag==8 and want:
                lines.extend([f"\tvar short: FixedArray[u8, {len(want)}]=fixed_new()",
                              "\tshort[0]=88",
                              f"\tif at_selection_canvas_fetch(event: {event}, payload: {literal(data.hex())}, edit state: state.as_mut_slice(), edit dst: short.as_mut_slice().take_mut({len(want)-1}))!={-2-len(want)}: return false",
                              "\tif state[0]!=3 or state[1]!=9 or short[0]!=88: return false"])
            capacity=f".take_mut({len(want)})" if tag==8 else ""
            lines.append(f"\tif at_selection_canvas_fetch(event: {event}, payload: {literal(data.hex())}, edit state: state.as_mut_slice(), edit dst: buf.as_mut_slice(){capacity})!={tag}: return false")
            lines.append(f"\tif state[0]!={tag or 5} or state[1]!={len(want)}: return false")
            if want:
                lines.append(f"\tif base_compare(a: buf.as_slice().take({len(want)}), b: {literal(want.hex())})!=0: return false")
        lines.append(f"\treturn buf[{n}]==67\n")
    else:
        raw,ends,single,present,want,status=publication(r)
        lines.extend([f"\tvar buf: FixedArray[u8, {1+len(want)}]=fixed_new()",f"\tbuf[{len(want)}]=88",
                      f"\tvar ends: FixedArray[u32, {max(1,len(ends))}]=fixed_new()"])
        for j,x in enumerate(ends):
            lines.append(f"\tends[{j}]={x}")
        lines.append(f"\tif at_selection_canvas(refs: {literal(raw.hex())}, ends: ends.as_slice().take({len(ends)}), single: {literal(single.hex())}, present: {str(present).lower()}, edit dst: buf.as_mut_slice())!={status}: return false")
        lines.append(f"\treturn buf[{len(want)}]==88 and base_compare(a: buf.as_slice().take({len(want)}), b: {literal(want.hex())})==0\n")
    return "\n".join(lines)

def publication(r):
    if "published" in r:
        parts=[m for _,m in r["refusals"]]
        single=r["single"]
        out=r["published"]
    else:
        parts=r["publish"]
        single=r["alone"]
        out=r["answer"]
    buf=bytearray()
    ends=[]
    for s in parts:
        buf.extend(s.encode())
        ends.append(len(buf))
    want=out.get("Err","").encode()
    status=len(want)+1 if "Err" in out else 0
    return buf,ends,(single or "").encode(),single is not None,want,status

def comparison(r):
    if "fetch_calls" not in r:
        raw,ends,single,present,want,status=publication(r)
        values=",".join(map(str,ends)) or '0'
        args=f"(LaserSliceU8){{(const uint8_t*){c_bytes(raw)},{len(raw)}}},(LaserSliceU32){{stops,{len(ends)}}},(LaserSliceU8){{(const uint8_t*){c_bytes(single)},{len(single)}}},{int(present)}"
        lines=["{",f"uint32_t stops[]={{{values}}};uint8_t msg[{len(want)+1}];"]
        for cap in sorted({max(0,len(want)-1),len(want)}):
            lines.append(f"msg[{cap}]=88;if(laser_at_selection_canvas({args},(LaserMutSliceU8){{msg,{cap}}},&end)||end!={status}||msg[{cap}]!=88)return 1;")
        if want:lines.append(f"if(memcmp(msg,{c_bytes(want)},{len(want)}))return 1;")
        if len(ends)>=2:
            lines.append(f"stops[0]={len(raw)+1};if(laser_at_selection_canvas({args},(LaserMutSliceU8){{msg,0}},&end)||end!=-1)return 1;")
            if raw:lines.append(f"stops[0]=1;stops[1]=0;if(laser_at_selection_canvas({args},(LaserMutSliceU8){{msg,0}},&end)||end!=-1)return 1;")
        return lines+["}"]
    seq=list(sequence(r))
    n=max(len(want) for _,data,tag,want in seq)
    lines=["{",f"uint32_t state[3]={{0,0,75}};uint8_t buf[{n+1}];"]
    def call(event,data,tag,cap,words=2):
        lines.append(f"buf[{cap}]=67;if(laser_at_selection_canvas_fetch({event},(LaserSliceU8){{(const uint8_t*){c_bytes(data)},{len(data)}}},"
                     f"(LaserMutSliceU32){{state,{words}}},(LaserMutSliceU8){{buf,{cap}}},&end)||end!={tag}||buf[{cap}]!=67||state[2]!=75)return 1;")
    call(0,b"",-1,0,1)
    call(1,b"",-2,0)
    before=0
    for event,data,tag,want in seq:
        cap=len(want)
        if before:
            call(0,b"",-2,0)
            call(4,b"",-2,0)
            if before!=3:call(3,b"", -2,0)
        if cap:
            call(event,data,-2-cap,cap-1)
            lines.append(f"if(state[0]!={before})return 1;")
        call(event,data,tag,cap)
        before=tag or 5
        lines.append(f"if(state[0]!={before}||state[1]!={len(want)}||memcmp(buf,{c_bytes(want)},{len(want)}))return 1;")
    call(1,b"", -2,0)
    return lines+["}"]
