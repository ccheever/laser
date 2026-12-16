"""One early-return build per imported function and per used owner method."""
import re, subprocess, os, json, tempfile
from pathlib import Path as P
import mutate

def entries(code,tree):
    installed='\n'.join(p.read_text() for p in (tree/'engine/core-engine/src').rglob('*.rs'))
    definitions=mutate.definitions(code)
    for k in sorted(set(re.findall(r'input_k::(\w+)\(',installed))):
        assert k in definitions and '@export_abi' in definitions[k],k
        yield k,k
    for owner,body in definitions.items():
        if body.startswith('owner '):
            for method in re.findall(r'\tfn (\w+)\(',body):
                if '.'+method+'(' in installed:
                    yield owner,method

def altered(source,name,owner):
    indent='\t' if owner else ''
    pattern=rf'(?m)^({indent}(?:pub )?fn {name}\(.*?\) -> (\w+):\n)(?:{indent}\t.*\n)+'
    def stub(m):
        zero={'bool':'false','f64':'0.0'}.get(m[2],'0')
        return m[1]+indent+'\treturn '+zero+'\n'
    result,n=re.subn(pattern,stub,source)
    assert n==1,(name,n)
    return result

def exercise(code,tree,work):
    cases=list(entries(code,tree))
    refused={}
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        path=P(tmp)/'early.lsrk'
        wasm=path.with_suffix('.wasm')
        for key,name in cases:
            label=key if key==name else key+'.'+name
            part=mutate.slice_for(code,{key})
            assert part,label
            mutant=altered(part,name,key!=name)
            path.write_text(mutate.slice_for(mutant,{key}))
            p=subprocess.run([os.environ['LASER'],'build',path,'--target=wasm32','--release','-o',wasm],
                capture_output=True,text=True)
            assert p.returncode==0,(label,p.stdout[-400:],p.stderr[-400:])
            q=subprocess.run(['node','oracle/early.js',wasm],capture_output=True,text=True,check=True,timeout=60)
            failures=json.loads(q.stdout)
            print('entry',label,len(failures),flush=True)
            if failures: refused[label]=failures[0]
    assert len(refused)==len(cases),[(k,n) for k,n in cases if (k if k==n else k+'.'+n) not in refused]
    return dict(entries=len(cases),refused=len(refused),first_failure=refused)
