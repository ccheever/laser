"""Seeded instance_plan cases over the adapter's word encoding.

oracle/adapter/instances.rs history_instance_input lays out the words:
flat view, cold region, router, dev, route enabled, mutations, wrapped
handlers, binding graph, keeps, ordinary, locals, framed, then the counts
of reached slots, slots and handlers, their rows and the node entry
frames. tasks() is oracle/instances.rs sample_plan, the branch order of
route_instances.rs instances(), restated over those words. The Rust
vectors cover the plans of the crate's fixtures. These cases reach the
flag combinations no fixture has, so each branch of web_instance_plan has
a test on both sides."""
import random

def tasks(m):
    out=[]
    def push(op,i): out.extend([op,*(i).to_bytes(4,'little')])
    flat,cold,router,dev,enabled,mutations,wrap,graph,keeps,ordinary,local,framed=m[:12]
    nr,ns,nh=m[12:15]
    reached=[(m[15+2*i],m[16+2*i]) for i in range(nr)]
    s0=15+2*nr
    slots=[(m[s0+2*j],m[s0+2*j+1]) for j in range(ns)]
    h0=s0+2*ns
    handlers=[(m[h0+2*i],m[h0+2*i+1]) for i in range(nh)]
    nodes=m[h0+2*nh:]
    if not flat:
        for i,(owner,frame) in enumerate(reached):
            if owner==0 or frame: continue
            if not any(o==owner and d for o,d in slots): push(1,i)
        if wrap: push(2,0)
        if not dev and not mutations:
            for i,(inp,route) in enumerate(handlers):
                if inp and route: push(3,i)
        for i in reversed(range(nr)):
            if reached[i][0]: push(4,i);push(16,i)
    if cold:
        push(5,0)
        return bytes(out)
    if router and not flat:
        for i,e in enumerate(nodes):
            if e: push(6,i)
    delayed=any(o and d for o,d in slots)
    push(7,int(delayed))
    if graph: push(8,0)
    if framed: push(9,0)
    if delayed:
        if keeps: push(9,1)
        push(9,2);push(9,3)
    if local: push(10,0)
    push(11,int(not keeps or ordinary))
    push(12,local)
    push(13,int(router and (dev or enabled)))
    if graph: push(14,0)
    push(15,graph)
    return bytes(out)

def cases(count=160,seed=0x5e1f):
    rng=random.Random(seed)
    out=[]
    for _ in range(count):
        flags=[rng.randint(0,1) for _ in range(12)]
        if rng.random()<0.7: flags[1]=0
        nr,ns,nh=rng.randint(0,3),rng.randint(0,3),rng.randint(0,3)
        owners=[0,1,2]
        m=flags+[nr,ns,nh]
        for _ in range(nr): m+=[rng.choice(owners),int(rng.random()<0.25)]
        for _ in range(ns): m+=[rng.choice(owners),rng.randint(0,1)]
        for _ in range(nh): m+=[rng.randint(0,1),rng.randint(0,1)]
        m+=[rng.randint(0,1) for _ in range(rng.randint(0,3))]
        out.append((m,tasks(m)))
    return out
