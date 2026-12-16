"""An early successful return is a fault even if the ordinary caller saw zero."""
import os,re,shutil,subprocess
from pathlib import Path

def bypass(work,log):
    base=work/'probe'
    base.mkdir(exist_ok=True)
    shutil.copy('oracle/adapter/probes.rs',base)
    functions=[]
    def change(m):
        functions.append(m[1])
        return m[0]+'\nif std::env::var("SKIP_TABS").as_deref()==Ok("'+m[1]+'"){return Ok(Default::default());}\n'
    bindings=(work/'abi/tabs.rs').read_text()
    text=re.sub(r'pub fn (cp_tab\w+)\(.*?\) -> Result<.*?> \{',change,bindings)
    assert functions
    (base/'tabs.rs').write_text(text)
    cmd='rustc --edition=2021 probes.rs -L ../abi -lstatic=tabs'
    subprocess.run(cmd.split(),cwd=base,check=True)
    subprocess.run(['./probes'],cwd=base,check=True)
    for name in functions:
        r=subprocess.run(['./probes'],cwd=base,env=dict(os.environ,SKIP_TABS=name),capture_output=True)
        assert r.returncode==101 and b'panicked' in r.stderr, name
    row=dict(command=cmd+' && ./probes',exit=0,refused=len(functions),bindings=functions)
    log.append(row)
    print(row,flush=True)

def direct(rust,work,run,log):
    source=(rust/'engine/core-plan/src/state/selection.rs').read_text()
    body=re.search(r'pub fn direct\(.*?\n}',source,re.S)[0]
    table=(rust/'plan/tables/format.json').read_text()
    generated=list((work/'capture-target/debug/build').glob('exact-plan*/**/out/format.rs'))
    assert generated
    fmt=generated[0].read_text()
    enum=re.search(r'pub enum Opcode \{.*?\n}',fmt,re.S)[0]
    (work/'direct_body.rs').write_text('#[derive(Clone,Copy)]\n'+enum+'\n'+body)
    shutil.copy('oracle/direct.rs',work)
    run(2,'rustc','--edition=2021','-O','direct.rs','-L','abi','-lstatic=tabs')
    n=int(run(2,'./direct'))
    assert n>=1000000
    log[-1].update(inputs=n)
