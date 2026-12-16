import shutil, subprocess, os, json
from pathlib import Path

def generate(work):
    # Ask Cargo for its actual artifact paths, including toolchain-specific layouts.
    cmd=['cargo','build','--offline','--locked','--message-format=json','-p','serde_json']
    data=subprocess.check_output(cmd,cwd=work/'tree',text=True)
    paths=[Path(f) for line in data.splitlines() for f in json.loads(line).get('filenames',[]) if f.endswith('.rlib')]
    serde=next(p for p in paths if p.name.startswith('libserde_json-'))
    shutil.copy('oracle/generate.rs',work)
    args=['rustc','--edition=2021','-O','-Awarnings','generate.rs','-L.','-lstatic=origin','--extern','serde_json='+str(serde)]
    subprocess.run(args+['-Ldependency='+str(p.parent) for p in paths],cwd=work,check=True)
    output=subprocess.check_output(['./generate'],cwd=work,text=True)
    n,errors,ids=map(int,output.split())
    assert n==1000000 and errors>0 and ids>0
    return dict(command=' '.join(cmd),driver='rustc -O generate.rs && ./generate',paths=n,documents=n,errors=errors,ids=ids)
