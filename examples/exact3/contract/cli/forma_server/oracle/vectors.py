from pathlib import Path
import extended
def lit(b):
    return 'b"'+''.join('\\x%02x'%x for x in b)+'"'

def replay(vectors):
    tests=[]
    for i,row in enumerate(vectors.splitlines()):
        if not row.startswith('line '):
            tests.append(extended.replay(i,row,lit))
            continue
        kind,x,limit,status,consumed,y=(row.split(' ')+[''])[:6]
        s=bytes.fromhex(x)
        ans=bytes.fromhex(y)
        lines=[f'pub fn test_cli_fs_line_{i}() -> bool:', 'facets fuel',
               'var state: FixedArray[u32,3]=fixed_new()',
               f'var line: FixedArray[u8,{max(1,len(s))}]=fixed_new()']
        for at in range(0,len(s)+3,3):
            chunk=s[at:at+3]
            done=b'\n' in chunk or not chunk
            tag=status if done else '0'
            lines.append(f'if cli_forma_serve_run(chunk: {lit(chunk)}, limit: {limit}, edit state: state.as_mut_slice(), edit line: line.as_mut_slice())!={tag}: return false')
            lines.append(f'if state[2]!={int(consumed)-min(at,len(s)) if done else len(chunk)}: return false')
            if done: break
        lines.append(f'return state[0]=={len(ans)} and line.as_slice().eq_at(0,{lit(ans)})')
        tests.append('\n\t'.join(lines))
    return '\n'.join(tests)+'\n'

def extra():
    import trace
    return '\n'.join(Path('oracle/'+f+'.lsrk').read_text() for f in ['misuse','transactions','admission'])+'\n'+trace.tests(lit)
