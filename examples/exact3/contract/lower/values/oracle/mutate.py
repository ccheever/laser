"""Keep production declarations unchanged. Select transitive definitions for a fast fault replay."""
from pathlib import Path
import os, re, subprocess, sys, tempfile, json

def focus(program):
    blocks={}
    imports=[]
    for part in re.split(r'\n(?=[^ \t\n])',program):
        if part.startswith('from '):
            imports.append(part.splitlines()[0])
        match=re.match(r'(?:pub )?(?:fn|record|const) (\w+)', part)
        if match:
            blocks[match[1]]=part
    live=set()
    todo=[k for k in blocks if k.startswith('test_cl_values_')]
    assert todo
    while todo:
        name=todo.pop()
        if name in live: continue
        live.add(name)
        for k in re.findall(r'\b\w+\b',blocks[name]):
            if k in blocks and k not in live: todo.append(k)
    return '\n'.join([part for k,part in blocks.items() if k in live])+'\n'

def main_for(program, file):
    # Retain all tests that transitively call anything defined by this file.
    # Run these in a single native process for the 40-fault sweep.
    decl=r'(?:pub )?(?:fn|record|const) (\w+)'
    blocks={m[1]:part for part in re.split(r'\n(?=[^ \t\n])',program)
            if (m:=re.match(decl,part))}
    deps=set(re.findall('^'+decl,file.read_text(),re.M))
    before=0
    while before!=len(deps):
        before=len(deps)
        for name,block in blocks.items():
            if name not in deps and deps.intersection(re.findall(r'\b\w+\b',block)):
                deps.add(name)
    names=[n for n in blocks if n.startswith('test_cl_values_') and n in deps]
    assert names,file
    code=focus('\n'.join(block for k,block in blocks.items()
                         if not k.startswith('test_cl_values_') or k in names))
    code+='\npub fn main() -> u32:\n  facets no_gc, fuel\n'
    return code+''.join(f'  if not {s}(): return {i+1}\n' for i,s in enumerate(names))+'  return 0\n'

if __name__=='__main__':
    sys.path.insert(0,os.environ['CL_VALUES_DRIVER'])
    import check as c
    c.src=Path.cwd()
    raw=(c.src/'oracle/vectors.tsv').read_text()
    cases=c.tests(raw)
    native=sys.argv[1]=='--native'
    if native:
        from faults import families
        keys=families[sys.argv[2]].split()
    else:
        keys=sys.argv[1:]
    selected={k:cases[k] for k in keys}
    with tempfile.TemporaryDirectory(dir=c.work) as tmp:
        path=Path(tmp)/'check.lsrk'
        # kmutate treats the < in ..< as a comparison. K has no ..<=
        # syntax. Exercise the intended extra iteration in the scratch
        # program instead of scoring a parser rejection as a test failure.
        code=c.program()
        if '..<=' in code:
            code,n=re.subn(r'\.\.<=([\w.]+):',r'..<(\1+1):',code)
            assert n==1
        program=focus(code+c.replay(selected))
        if native: program=main_for(program,c.src/(sys.argv[2]+'.lsrk'))
        path.write_text(program)
        (Path(tmp)/'types.lsrk').write_bytes((c.root/'types.lsrk').read_bytes())
        env=dict(os.environ)
        if sys.platform=='darwin': env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
        if native:
            p=subprocess.run([c.laser,'run','check.lsrk','--entry','main'],cwd=tmp,env=env,capture_output=True,text=True)
            if p.returncode:
                check=subprocess.run([c.laser,'check','check.lsrk'],cwd=tmp,env=env,capture_output=True,text=True)
                if check.returncode:
                    Path(env['CL_VALUES_INVALID']).write_text(check.stdout[-1200:]+check.stderr[-1200:])
                print(p.stderr[-300:])
            sys.exit(0 if p.returncode==0 and p.stdout.strip()=='0' else 1)
        p=subprocess.run([c.laser,'test',str(path),'--json','--native-timeout-ms','3600000'],
                         cwd=tmp,env=env,capture_output=True,text=True)
        try:
            report=json.loads(p.stdout)
            entry,=report['entries']
            assert entry['path']==str(path) and entry['status']=='complete'
            assert report['entry_errors']==0 and entry['tests']
            assert all(t['status'] in ('passed','failed') for t in entry['tests'])
            assert report['ok']==(p.returncode==0) and bool(report['failed'])==(p.returncode==1)
        except (ValueError,KeyError,AssertionError):
            Path(env['CL_VALUES_INVALID']).write_text(p.stdout[-1200:]+p.stderr[-1200:])
            sys.exit(1)
        sys.exit(p.returncode)
