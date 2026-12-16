"""In scratch only, bypass a single generated binding and test the observed reply."""
from pathlib import Path
import os,re,shutil,subprocess
def audit(work,entries):
    path=work/'bypass'
    (path/'abi').mkdir(parents=True,exist_ok=True)
    import owners
    for binding,program,lib,prefix in [(n,n+'_checks',n,'r#') for n in owners.units]+[('store','audit','rowstore','r#'),('rows','probes','cprows','cp_rows_')]:
        names=[]
        def trap(m):
            name=m[1]
            names.append(name)
            return m[0]+'\nif std::env::var("CP_ROWS_SKIP").as_deref()==Ok("'+name+'"){return Ok(Default::default());}\n'
        src=(work/'abi'/(binding+'.rs')).read_text()
        src=re.sub(r'pub fn ('+prefix+r'\w+)\(.*?\) -> Result<.*?> \{',trap,src)
        assert names
        (path/'abi'/(binding+'.rs')).write_text(src)
        shutil.copy('oracle/adapter/'+program+'.rs',path)
        cmd=['rustc','--edition=2021',program+'.rs','-L','../abi','-lstatic='+lib]
        subprocess.run(cmd,cwd=path,check=True)
        subprocess.run(['./'+program],cwd=path,check=True)
        for name in names:
            r=subprocess.run(['./'+program],env=dict(os.environ,CP_ROWS_SKIP=name),cwd=path,stderr=subprocess.PIPE,timeout=10)
            assert r.returncode==101 and b'panicked' in r.stderr,name
        row=dict(command=' '.join(cmd)+' && ./'+program,exit=0,bypasses_refused=len(names),bindings=names)
        entries.append(row)
        print(row,flush=True)
