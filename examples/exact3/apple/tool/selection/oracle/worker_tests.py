"""Replay carrier path selection, request order and terminal state."""

def sequence(row):
    calls=row["worker_calls"]
    assert len(calls)==3 and calls[0]=="limit" and row["op"] in (3,4,5)
    size=len(calls[1].encode())
    return [(0,1,1,0),(1,2,2,size),(2 if row["hourly"] is None else 1,row["op"],row["op"],0),
            (2 if row["fail"] else 1,6 if "Err" in row["result"] else 0,6,0)]

def test_lines(i,r,literal):
    key=r["worker_calls"][1].encode()
    n=len(key)
    present=str(r["target"] is not None).lower()
    lines=[f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel",
           "\tvar state: FixedArray[u32, 3]=fixed_new()",
           f"\tvar key: FixedArray[u8, {n+1}]=fixed_new()",
           f"\tkey[{n}]=91", "\tstate[2]=83"]
    for event,reply,phase,size in sequence(r):
        lines.append(f"\tif at_selection_drawing_worker(target: {present}, event: {event}, edit state: state.as_mut_slice(), edit request: key.as_mut_slice())!={reply}: return false")
        lines.append(f"\tif state[0]!={phase} or state[1]!={size}: return false")
        if size:
            lines.append(f"\tif base_compare(a: key.as_slice().take({n}), b: {literal(key.hex())})!=0: return false")
    lines.append(f"\treturn key[{n}]==91 and state[2]==83\n")
    return "\n".join(lines)

def comparison(r):
    key=r["worker_calls"][1]
    n=len(key)
    target=int(r["target"] is not None)
    lines=["{",f"uint8_t key[{n+1}]={{0}};uint32_t state[3]={{0,0,83}};key[{n}]=91;"]
    def call(event,reply,s=2,b=n):
        lines.append(f"if(laser_at_selection_drawing_worker({target},{event},(LaserMutSliceU32){{state,{s}}},"
                     f"(LaserMutSliceU8){{key,{b}}},&end)||end!={reply}||state[2]!=83||key[{n}]!=91)return 1;")
    call(0,-1,s=1)
    call(1,-2)
    for event,reply,phase,size in sequence(r):
        if phase==2:
            call(2,-2)
            call(1,-n,b=n-1)
            lines.append(f"if(state[0]!=1||state[1]||key[{n-1}]||key[0])return 1;")
        elif phase>=3:
            call(0,-2)
            call(3,-2)
        call(event,reply)
        lines.append(f"if(state[0]!={phase}||state[1]!={size})return 1;")
        if size:
            lines.append(f'if(memcmp(key,"{key}",{n}))return 1;')
    call(1,-2)
    return lines+["}"]
