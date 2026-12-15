"""Record K requests and host replies separately from the stock answers."""
import json,struct
from collections import Counter
from pathlib import Path

def observe(x):
    for name,body in [
        ('let mut op = k::gd_patch_begin(&a, &mut s).unwrap();','println!("begin {:?}",a);'),
        ('let mut saved = SavedChildren(arena, [None; 32]);','println!("cells {:?}",cells);'),
        ('op = k::gd_patch_step(op, &r, &cells, &mut s).unwrap();',
         'println!("step {} {} {:?}",op,i,r);')]:
        assert x.count(name)==1,name
        x=x.replace(name,body+'\n'+name)
    return x

def pack(actual,stock):
    result=[]
    calls=[]
    actions=Counter()
    counts=set()
    a=cells=None
    events=[]
    answers=iter(s for s in stock if s.startswith('published '))
    for s in actual:
        if s.startswith('begin '):
            a=json.loads(s[6:])
        elif s.startswith('cells '):
            cells=json.loads(s[6:])
        elif s.startswith('step '):
            _,op,i,r=s.split(' ',3)
            r=json.loads(r)
            while r and r[-1]==0:r.pop()
            events.append([int(op),int(i),len(r),*r])
            actions[int(op)]+=1
        else:
            calls.append(s)
            if s.startswith('published '):
                assert s==next(answers)
                if events:
                    final=int(s[-1])
                    key=(final,tuple(row[0] for row in events))
                    if key not in counts:
                        counts.add(key)
                        words=[len(a),len(cells),len(events),final]+a+cells+sum(events,[])
                        result.append(struct.pack('<'+'q'*len(words),*words).hex())
                events=[]
                a=cells=None
    assert result and next(answers,None) is None
    Path('patch/oracle/traces.tsv').write_text('\n'.join(result)+'\n')
    print('Replay traces',len(result),'requests',sorted(actions.items()),flush=True)
    return calls,dict(requests=actions,traces=len(result))
