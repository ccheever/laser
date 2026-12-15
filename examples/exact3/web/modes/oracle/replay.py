import re
from pathlib import Path

def literal(x):
    if x.startswith('x'):
        return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else '\\x%02x'%c for c in bytes.fromhex(x[1:]))+'"'
    return x[1:]

def replay(src, rows):
    tests=[]
    for i,row in enumerate(rows):
        name,*args,answer = row.split('\t')
        params,rt = re.search('fn '+name+r'\((.*?)\) -> (\w+):',src).groups()
        pars=params.split(',')
        labels=[p.split(':')[0].strip() for p in pars]
        args=[p+':'+literal(a) for p,a in zip(labels,args)]
        lines=[f'pub fn test_web_modes_{i}() -> bool:', 'facets fuel']
        if 'edit dst' not in labels:
            assert len(args)==len(labels),name
            expected = ('true' if answer=='n1' else 'false') if rt=='bool' else literal(answer)
            lines.append(f'return {name}('+', '.join(args)+f')=={expected}')
        else:
            assert len(args)+1==len(labels),name
            text = answer.startswith('x')
            size = len(answer)//2 if text else 0
            prefix = f'{name}('+', '.join(args)+', edit dst:buf.as_mut_slice().take_mut('
            lines.append(f'var buf: FixedArray[u8,{max(1,size)}]=fixed_new()')
            if size:
                lines.append(f'if {prefix}{size-1}))!=-1: return false')
            lines.append(f'let n={prefix}{size}))')
            if text:
                lines.append(f'return n=={size} and buf.as_slice().eq_at(0,{literal(answer)})')
            else:
                lines.append(f'return n=={literal(answer)}')
        tests.append('\n\t'.join(lines))
    return src+'\n'+'\n\n'.join(tests)+'\n'

def captured(work):
    cases=set()
    for label in ['capture','census']:
        for line in (work/label/'trace').read_text().splitlines():
            cases.add(line.split('\t',1)[1])
    return ''.join(s+'\n' for s in sorted(cases))
