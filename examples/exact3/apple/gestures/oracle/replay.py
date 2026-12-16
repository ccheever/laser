"""Translate observed motion replies into tests of Apple publication."""
from pathlib import Path

def packed(values):
    return 'b"'+''.join('\\x%02x'%int(x) for x in values)+'"'

def pairs(s):
    return packed(x for cell in s.split() for x in cell.split(':'))

def replay(vectors):
    tests=[]
    for line in vectors.splitlines():
        name,*v=line.split()
        if name=="state":
            state,*tags=v
            body=["var tags: FixedArray[u32,32]=fixed_new()"]
            for i,t in enumerate(tags): body.append(f"tags[{i}]={t}")
            expr=f"apple_gesture_state(tags.as_slice().take({len(tags)}))=={state}"
        else:
            body=[]
            if name in ("queue","carry"):
                incoming,info,codes,cues,commits=line[5:].split('|')
                *states,node,cap=info.split()
                batches=incoming.rstrip().rstrip('/').split('/')
                from itertools import accumulate
                ends=list(accumulate(len(batch.split()) for batch in batches))
                assert len(ends)==len(states) and ends[-1]<=8
                incoming=" ".join(batches)
                expr=f"apple_gesture_queue_case(input: {pairs(incoming)}, ends: {packed(ends)}, states: {packed(states)}, node: {node}, cap: {cap}, codes: {packed(codes.split())}, remain: {pairs(cues)}, pending: {pairs(commits)})"
            elif name=="clock":
                now,clock,end,ok=v
                assert ok=="true"
                expr=f"f64_to_bits(apple_gesture_observe(now: f64_from_bits({now}), clock: f64_from_bits({clock})))=={end}"
            elif name=="port":
                i,bits,ok=v
                body+=["var g: FixedArray[f64,9]=fixed_new()","for i in 0..<9: g[i]=1.0",f"g[{i}]=f64_from_bits({bits})"]
                expr=f"apple_gesture_viewport(ok: true, g: g.as_slice())=={ok}"
            elif name=="drop":
                n,ok=v
                expr=f"apple_gesture_commit(wire: 17, bytes: {n})=={ok}"
            elif name=="style":
                i,bits,ok=v
                expr=f"(apple_gesture_observe_style(prop: {i}, x: f64_from_bits({bits}), y: 0.0) and apple_gesture_observe_when_idle(height: {i}==4, registered: false, held: false, same: false))=={ok}"
            elif name=="idle":
                z,w,lab,ok=v
                expr=f"apple_gesture_observe_when_idle(height: false, registered: false, held: false, same: apple_gesture_target_equal(present: true, x: 10.0, y: 12.0, z: f64_from_bits({z}), w: f64_from_bits({w}), lab: {lab}, tx: 10.0, ty: 12.0, tz: 0.0, tw: 0.0, target_lab: false))=={ok}"
            elif name=="scroll":
                i,axis,a,b,c,bits=v
                expr=f"apple_gesture_axes({i})=={axis} and apple_gesture_scroll_arbitration(simultaneous: {a}, failure: {b}, block: {c})=={bits}"
            else:
                raise ValueError(line)
        body.append('return '+expr)
        tests.append(f"@export_abi\npub fn test_gesture_{name}_{len(tests)}() -> bool:\n\t"+"\n\t".join(body)+"\n")
    return Path("oracle/boundary.lsrk").read_text()+Path("oracle/queue.lsrk").read_text()+"\n".join(tests)
