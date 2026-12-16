import re,shutil
from pathlib import Path
from adapter.install import command,server

def verify(work,rust,run,report):
    source=command((rust/'src/forma.rs').read_text())+server((rust/'src/forma_serve.rs').read_text())
    names=sorted(set(re.findall(r'(?:fs_ffi|k)::(cli_\w+)\(',source)))
    expected=sorted(re.findall(r'pub fn (cli_\w+)\(',''.join(p.read_text() for p in Path('.').glob('*.lsrk'))))
    assert names==expected and len(names)>0,(names,expected)
    abi=(work/'abi/server.rs').read_text()
    for name in names:
        pattern=r'(pub fn '+name+r'\(.*? -> Result<(\w+), LaserError> \{)'
        abi,n=re.subn(pattern,lambda m:m[1]+'\nif crate::BYPASS.get()=="'+name+'"{return Ok(Default::default());}',abi)
        assert n==1,name
    (work/'controlled.rs').write_text(abi)
    (work/'bindings.txt').write_text('\n'.join(names))
    (work/'control.rs').write_text('thread_local! { static BYPASS:std::cell::Cell<&\'static str>=std::cell::Cell::new(""); }\n'+Path('oracle/control.rs').read_text())
    run(2,'rustc','--edition=2021','control.rs','-L','.','-lstatic=server','-o','control')
    out=run(2,'./control')
    assert out.splitlines()==['refused '+n for n in names],out
    report['binding_bypasses_refused']=names
