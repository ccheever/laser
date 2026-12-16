import json, os, re, subprocess, sys
from pathlib import Path

def vectors():
    return ''.join(sorted(line for name in ('vectors','manifest','audit')
                          for line in Path('oracle/'+name+'.jsonl').read_text().splitlines(True)))

def source(files=None):
    return re.sub(r'^from .*import .*', "", "\n".join(Path(x).read_text() for x in files or Path("order").read_text().splitlines()), flags=re.M)+"\n"

def lit(data):
    if isinstance(data,str): data=data.encode()
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else '\\x%02x'%x for x in data)+'"'

def replay(rows, name=None):
    tests=''
    src=source()
    for i,(op,args,want,bad) in enumerate(rows):
        sig=re.search(r'pub fn at_world_'+op+r'\((.*)\) -> i64:',src)[1]
        params=[part.strip().split(':')[0] for part in sig.split(',')]
        call=[]
        body=''
        for k,v in zip(params,args):
            arg=str(v).lower() if isinstance(v,int) else lit(v)
            call.append(k+': '+arg)
        if op=='assembled':
            body+=f'\tvar t: FixedArray[u8,{len(args[0])+64*len(args[1])}]=fixed_new()\n'
            call.append('edit t: t.as_mut_slice()')
        if 'edit e' in params:
            size=len(args[0].encode()) if isinstance(args[0],str) else len(args[0])
            body+=f'\tvar e: FixedArray[u32,{16*(2+size)}]=fixed_new()\n\tvar t: FixedArray[u8,{max(1,size)}]=fixed_new()\n'
            call.extend(['edit e: e.as_mut_slice()','edit t: t.as_mut_slice()'])
        call.append('edit d: d.as_mut_slice()')
        body+=f'\tvar d: FixedArray[u8,{max(1,len(want))}]=fixed_new()\n'
        body+=f'\tlet r=at_world_{op}('+', '.join(call)+')\n'
        body+=f'\treturn r=={len(want)+(int(bad)<<32)}'
        if want: body+=f' and d.as_slice().eq_at(0,{lit(want)})'
        tests+=f'pub fn test_at_world_{op}_{i}() -> bool:\n\tfacets no_gc, fuel\n{body}\n\n'
    if name:
        cases = Path('oracle/'+name+'.lsrk')
        if cases.exists(): tests += cases.read_text()
        if name == 'manifest':
            jobs = Path('oracle/jobs.lsrk').read_text()
            tests += jobs[jobs.index('pub fn test_at_world_json_capacity'):jobs.index('pub fn test_at_world_diagnostic_capacity')]
        return tests
    return tests + ''.join(Path('oracle/'+n+'.lsrk').read_text() for n in ('jobs','audit','manifest'))


def focused(name, rows):
    implementation=Path(name+'.lsrk').read_text()
    ops=set(re.findall(r'pub fn at_world_(\w+)\(',implementation))
    selected=[r for r in rows if r[0] in ops]
    files=None
    if name in ('audit','manifest'):
        files=['vendor/base/007/text.lsrk','escape.lsrk','bytes.lsrk']
        if name=='manifest':
            files+=['sets.lsrk','vendor/base/007/fields.lsrk','vendor/base/007/number.lsrk','vendor/base/007/radix.lsrk','vendor/base/007/pull.lsrk','vendor/base/007/json.lsrk']
        files.append(name+'.lsrk')
    tests=replay(selected,name)
    if not tests:
        tests=Path('oracle/jobs.lsrk').read_text()
    return source(files)+tests

def execute(program):
    work=Path(os.environ['TMPDIR']).resolve()
    (work/'test.lsrk').write_text(program)
    env=os.environ.copy()
    if 'AT_SDKROOT' in env: env['SDKROOT']=env['AT_SDKROOT']
    p=subprocess.run([env['LASER'],'test','test.lsrk'],cwd=work,env=env,text=True,capture_output=True)
    result=p.stdout+p.stderr
    (work/'results.log').write_text(result)
    return p.returncode,result

def test(program,mutant=False):
    n=program.count('pub fn test_at_world_')
    code,result=execute(program)
    if mutant:
        if not code: return False
        if 'FAIL test_at_world_' not in result: raise ValueError(result[-900:])
    elif not n or code or f'{n}/{n} passed' not in result or '3-arm parity' not in result:
        raise ValueError(result[-1000:])
    print(result[-320:],flush=True)
    return True

if __name__=='__main__':
    rows=list(map(json.loads,vectors().splitlines()))
    if sys.argv[1]=='fast': test(focused(sys.argv[2],rows))
    else: test(source()+replay(rows))
