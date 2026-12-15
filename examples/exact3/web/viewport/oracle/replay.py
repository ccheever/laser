import json
from pathlib import Path

def cases(rows,literal):
    tests=[]
    for i,(op,f,id,s,x,meta,answer) in enumerate(rows):
        status=0 if 'Ok' in answer else 5
        expect=next(iter(answer.values())).encode()
        a,b=literal(s.encode()),literal(x.encode())
        n=len(expect)
        size=max(1,len(s.encode())+len(x.encode())+8192,n)
        t=[f'pub fn test_web_viewport_case_{i}() -> bool:', '\tfacets fuel',
           f'\tvar m: FixedArray[u32,{max(len(meta),1)}]=fixed_new()',
           '\tvar status: FixedArray[u32,1]=fixed_new()',f'\tvar dst: FixedArray[u8,{size}]=fixed_new()']
        t.extend(f'\tm[{j}]={v}' for j,v in enumerate(meta) if v)
        t.extend([f'\tlet n=web_viewport_emit(op: {op},flags: {f},id: {id},source: {a},extra: {b},meta: m.as_slice().take({len(meta)}),edit status: status.as_mut_slice(),edit dst: dst.as_mut_slice())',
            f'\treturn n=={n} and status[0]=={status} and dst.as_slice().eq_at(0,{literal(expect)})'])
        tests.append('\n'.join(t))
    return '\n'.join(tests)+'\n'
