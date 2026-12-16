import json,re
from pathlib import Path

def literal(x):
    if isinstance(x,str):
        return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else f'\\x{c:02x}' for c in x.encode())+'"'
    return json.dumps(x)

def replay(rows,src):
    labels = {}
    for fn,params in re.findall(r'^pub fn (at_\w+)\((.*?)\) ->',src,re.M):
        labels[fn]=[x.strip().split(':')[0] for x in params.split(',')]
    cases=[]
    for i,(op,inputs,expected) in enumerate(rows):
        fn=op if op.startswith('at_') else 'at_origin_'+op
        names=labels[fn]
        out=names[-1]=='edit dst'
        assert len(inputs)+int(out)==len(names),(fn,names,inputs)
        lines=[f'pub fn test_origin_{op}_{i}() -> bool:','\tfacets fuel']
        args=[]
        for name,value in zip(names,inputs):
            if isinstance(value,list):
                lines.append(f'\tvar table: FixedArray[u32, {len(value)}]=fixed_new()')
                lines.extend(f'\ttable[{j}]={elem}' for j,elem in enumerate(value))
                args.append(name+': table.as_slice()')
            else:
                args.append(name+': '+literal(value))
        if out:
            cap=max(1,len(expected.encode()) if isinstance(expected,str) else 16)
            lines.append(f'\tvar buffer: FixedArray[u8, {cap}]=fixed_new()')
            args.append('edit dst: buffer.as_mut_slice()')
        call=fn+'('+', '.join(args)+')'
        if isinstance(expected,str):
            n=len(expected.encode())
            if n:
                lines.append(f'\tif {call.replace("buffer.as_mut_slice()", "buffer.as_mut_slice().take_mut(0)")}!=-{n}: return false')
            lines.append(f'\tlet actual={call}')
            lines.append(f'\treturn actual=={n} and buffer.as_slice().eq_at(0,{literal(expected)})')
        else:
            lines.append(f'\treturn {call}=={literal(expected)}')
        cases.append('\n'.join(lines))
    if any(r[0]=='unit_map' for r in rows):
        cases.append(Path(__file__).with_name('limit.lsrk').read_text())
    return '\n\n'+'\n\n'.join(cases)+'\n'
