"""Refuse a skipped call for each windows export and each owner operation."""
import os, re, shutil, subprocess as sp
from pathlib import Path

def audit(work,entries):
    dest=work/'bypass'
    (dest/'abi').mkdir(parents=True,exist_ok=True)
    for binding,probe,prefix in [('windows','abi_probe','cp_(?!carried_kind)'),('zero','zero_probe','r#'),('mount','probe','r#')]:
        names=[]
        def instrument(m):
            names.append(m[1])
            return m[0]+'\nif std::env::var("CP_SKIP").as_deref()==Ok("'+m[1]+'") {return Ok(Default::default());}\n'
        code=(work/'abi'/(binding+'.rs')).read_text()
        code=re.sub(r'pub fn ('+prefix+r'\w+)\(.*?\) -> Result<.*?> \{',instrument,code)
        assert names and len(names)==len(set(names))
        (dest/'abi'/(binding+'.rs')).write_text(code)
        shutil.copy('oracle/'+probe+'.rs',dest)
        cmd=['rustc','--edition=2021',probe+'.rs','-L','../abi','-lstatic='+binding]
        sp.run(cmd,cwd=dest,check=True)
        sp.run(['./'+probe],cwd=dest,check=True)
        refused=[]
        for name in names:
            result=sp.run(['./'+probe],cwd=dest,env=dict(os.environ,CP_SKIP=name),stderr=sp.PIPE,timeout=30)
            if result.returncode==101 and b'panicked' in result.stderr: refused.append(name)
        row=dict(command=' '.join(cmd)+' && ./'+probe,bindings=names,bypasses_refused=len(refused),exit=int(names!=refused))
        entries.append(row)
        print(row,flush=True)
        assert names==refused,set(names)-set(refused)
