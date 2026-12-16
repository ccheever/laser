import os, re, shutil, subprocess
from pathlib import Path

def audit(work,run,evidence):
    abi=(work/'abi/admission.rs').read_text()
    pattern=r'pub fn ((?:cp|core)_\w+)\([^\n]+\) -> Result<[^\n]+\{'
    names=re.findall(pattern,abi)
    assert names and len(names)==len(set(names))
    changed=re.sub(pattern,lambda m:m[0]+'''
    if std::env::var_os("CP_ADMISSION_SKIP").is_some() {return Ok(Default::default());}
''',abi)
    (work/'audit_ffi.rs').write_text(changed)
    shutil.copy('oracle/audit.rs',work)
    run(2,'rustc','--edition=2021','-O','audit.rs','-L','abi','-lstatic=cpadm')
    p,row=run(2,'./audit')
    assert p.stdout.strip()==f'{len(names)} 0'
    row.update(exports=len(names))
    p=subprocess.run(['./audit'],env=dict(os.environ,CP_ADMISSION_SKIP='1'),cwd=work,capture_output=True,text=True)
    assert p.returncode==1 and sorted(p.stderr.splitlines())==sorted(names),p.stderr
    evidence['rungs']['2'].append(dict(command='CP_ADMISSION_SKIP=1 ./audit',exit=p.returncode,bypasses_detected=len(names)))
