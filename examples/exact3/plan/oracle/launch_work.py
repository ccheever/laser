"""Harvest the cost law and deliberate violations without charging the recorder."""
import hashlib
from pathlib import Path
import struct
from projections import Cursor

def instrument(text):
    def replace(old,new):
        nonlocal text
        assert text.count(old)==1,old
        text=text.replace(old,new)

    bound='let bound = bound(&plan);'
    replace(bound,bound+' capture::work(0,&plan,&set,n as u64,0);')
    replace('let (one, eight) = (derive(&plan(1)), derive(&plan(8)));','''
    let first = plan(1);
    let one = derive(&first);
    capture::work(1,&first,&one,1,0);
    let last = plan(8);
    let eight = derive(&last);
    capture::work(1,&last,&eight,8,0);''')
    built='(BOXED.with(Cell::get) - before + 1, set.visits[2])'
    replace(built,f'''let observed = {built};
    capture::work(2,plan,&set,observed.0.into(),observed.1.into());
    observed''')
    held='let [live, peak] = LIVE.with(Cell::get);'
    replace(held,held+'''
    capture::work(3,plan,&set,(peak-before) as u64,(live-before) as u64);
    capture::record_launch(plan, &set);''')
    return text

def verify(folder):
    data=Cursor((folder/'costs.dat').read_bytes())
    digest=hashlib.sha256()
    observed=[[] for _ in range(4)]
    while data.pos<len(data.data):
        start=data.pos
        mode=data.tag(4)
        assert data.blob().startswith(b'EXPL')
        reads=struct.unpack('<8I',data.take(32))
        limits=struct.unpack('<8I',data.take(32))
        # Host allocation sizes are observations. Only inputs, counters,
        # limits, scale factors and node charges enter the portable hash.
        digest.update(data.data[start:data.pos])
        pair=data.take(16)
        if mode!=3:
            digest.update(pair)
        a,b=struct.unpack('<QQ',pair)
        if mode==0:
            assert a in (1,8) and b==0
            observed[0].append([(i,v,limits[i]) for i,v in enumerate(reads) if i!=6 and v>limits[i]])
        elif mode==1:
            assert a==(1,8)[len(observed[1])%2] and b==0
            observed[1].append(reads)
        elif mode==2:
            assert b==reads[2]
            observed[2].append((a,b))
        else:
            assert a>=b
            observed[3].append((a,b))
    law,linear,nodes,held=observed
    assert list(map(len,observed))==[26,14,4,18]
    assert law[:18]==[[]]*18
    assert law[18:]==[[(3,2,1)],[(3,44,8)],[(4,2,1)],[(4,64,8)],
                      [(5,2,1)],[(5,72,8)],[(0,2,1)],[(0,72,8)]]
    differences=[[j for j,v in enumerate(x) if 8*v!=y[j]] for x,y in zip(linear[::2],linear[1::2])]
    assert differences==[[]]*5+[[1],[7]]
    assert nodes[::2]==[(3,3),(256,256)] and all(a>b for a,b in nodes[1::2])
    assert all(held[i][0]==held[i+1][0]<4097 for i in range(9,17,2))
    assert held[-1][0]>=4097
    return dict(sha256=digest.hexdigest(),law=len(law),linear=len(linear),
                constructed=len(nodes),held=len(held))
