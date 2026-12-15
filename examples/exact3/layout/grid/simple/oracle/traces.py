"""Check whole answers against Rust, then preserve a compact regression trace."""
from collections import Counter
from pathlib import Path
import json,struct

def instrument(x):
    for before,after in [
        ('let mut op = k::gd_simple_start(&initial, &mut s).unwrap();','println!("initial {:?}",initial);'),
        ('op = k::gd_simple_step(op, a, &mut s).unwrap();','println!("step {} {} {:?}",op,i,a);')]:
        assert x.count(before)==1
        x=x.replace(before,after+'\n'+before)
    return x

def pack(actual,expected):
    lengths=[0,3,6,17,2,0,0,65,2,1,3,9,3,4,0,11,19,10,2,0,5,0,9]
    seen=set()
    counts=Counter()
    traces=[]
    outputs=[]
    initial=None
    for line in actual:
        if line.startswith('initial '):
            assert initial is None
            initial=json.loads(line[8:])
            events=[]
        elif line.startswith('step '):
            _,op,i,a=line.split(' ',3)
            op=int(op)
            row=json.loads(a)[:lengths[op]]
            while row and row[-1]==0: row.pop()
            events.append([op,int(i),len(row),*row])
            counts[op]+=1
        else:
            assert line==expected[len(outputs)],(len(outputs),line[:150],expected[len(outputs)][:150])
            outputs.append(line)
            if line.startswith('decision ') and initial is not None:
                outcome=int(line.split()[1])
                key=(outcome,tuple(sorted(set(row[0] for row in events))),initial[1],initial[2])
                if key not in seen:
                    seen.add(key)
                    words=[len(events),outcome,*initial]+sum(events,[])
                    traces.append(struct.pack('<'+'q'*len(words),*words).hex())
                initial=None
    assert initial is None and traces
    Path('simple/oracle/traces.tsv').write_text('\n'.join(traces)+'\n')
    print('Cold traces',len(traces),sorted(counts.items()),flush=True)
    return outputs,dict(requests=counts,traces=len(traces))
