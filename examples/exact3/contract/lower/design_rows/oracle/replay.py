"""Produce calls and exact prefix comparisons from Rust records."""
import json,re

def lit(s):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else f'\\x{c:02x}' for c in s)+'"'

def emit(source, data):
    tests=[]
    for i,case in enumerate(data.removesuffix('\n').split('\n')):
        name,values,result=json.loads(case)
        params=re.search(r'pub fn cl_'+name+r'\((.*)\) ->',source)[1]
        args=[]
        body=[]
        labels=[]
        for p in reversed(params.split(',')):
            part=p.strip().split(':')
            if len(part)>1: ty=part[1].strip()
            labels.insert(0,(part[0],ty))
        assert len(values)==sum(not l.startswith('edit ') for l,t in labels),case
        outputs=[]
        for j,(label,ty) in enumerate(labels):
            local=f'x{j}'
            if label.startswith('edit '):
                expected=result if type(result)==list else result[label[5:]]
                n=len(expected)
                if type(result)==dict: n=result.get('cap_'+label[5:],n)
                body.append(f'var {local}: FixedArray[{ty[6:-1]},{max(1,n)}]=fixed_new()')
                arg=local+'.as_mut_slice()'+('' if n else '.take_mut(0)')
                if ty=='Slice[u8]':
                    if isinstance(expected,str): expected=list(expected.encode())
                    outputs.append(f'if not {local}.as_slice().eq_at(0,{lit(expected)}): return false')
                else:
                    for k,v in enumerate(expected): outputs.append(f'if {local}[{k}]!={v}: return false')
            else:
                value=values.pop(0)
                if ty=='Slice[u8]':
                    arg=lit(value.encode() if type(value)==str else value)
                elif ty.startswith('Slice'):
                    body.append(f'var {local}: FixedArray[{ty[6:-1]},{max(1,len(value))}]=fixed_new()')
                    for k,v in enumerate(value):
                        if v: body.append(f'{local}[{k}]={v}')
                    arg=local+'.as_slice()'+('' if value else '.take(0)')
                elif ty=='f64' and isinstance(value,dict):
                    arg=f"f64_from_bits({value['bits']})"
                else: arg=str(value).lower()
            args.append(label+': '+arg)
        want=len(result) if type(result)==list else result['ret'] if type(result)==dict else result
        body.append(f"if cl_{name}({', '.join(args)})!={str(want).lower()}: return false")
        tests.append(f'\n@export_abi\npub fn test_cl_design_rows_{i}() -> bool:\n  '+'\n  '.join(body+outputs+['return true'])+'\n')
    return ''.join(tests)
