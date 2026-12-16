from pathlib import Path
import json,re

def literal(s):
    if isinstance(s,str):
        s=s.encode()
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92)
                         else f'\\x{c:02x}' for c in s)+'"'

def tests():
    declarations='\n'.join(p.read_text() for p in sorted(Path().glob('*.lsrk')))
    result=[]
    for i,line in enumerate(Path('oracle/vectors.jsonl').read_text().splitlines()):
        op,args,answer=json.loads(line)
        name='web_sources_'+op
        sig=re.search('pub fn '+name+r'\((.*)\) -> i64:',declarations)[1]
        params=sig.split(', ')
        types=['']*len(params)
        for j in reversed(range(len(params))):
            if ':' in params[j]:
                ty=params[j].split(': ')[1]
            types[j]=ty
        result.append(f'pub fn test_web_sources_fixture_{i}_{op}() -> bool:')
        call=[]
        for j,param in enumerate(params):
            label=param.split(':')[0]
            if label.startswith('edit '):
                var=label.split(' ')[1]
                size=1 if var=='marks' else 4096
                result.append(f'\tvar {var}: FixedArray[u8,{size}]=fixed_new()')
                value=f'{var}.as_mut_slice()'
            elif types[j]=='Slice[u32]':
                nums=args[j]
                result.append(f'\tvar a{j}: FixedArray[u32,{max(1,len(nums))}]=fixed_new()')
                for k,x in enumerate(nums):
                    if x: result.append(f'\ta{j}[{k}]={x}')
                value=f'a{j}.as_slice().take({len(nums)})'
            elif types[j]=='Slice[u8]':
                value=literal(args[j])
            else:
                value=str(args[j])
            call.append(label+': '+value)
        result.append('\tlet actual='+name+'('+', '.join(call)+')')
        if 'Err' in answer:
            result.append('\tif actual>=0: return false')
            result.append('\tlet n=web_sources_error(code: actual, edit dst: dst.as_mut_slice())')
        else:
            result.append('\tlet n=actual')
        want=next(iter(answer.values()))
        result.append(f'\treturn n=={len(want.encode())} and dst.as_slice().eq_at(0,{literal(want)})')
    return '\n'.join(result)+'\n'
