"""Exercise every production FFI signature and reject an early default return."""
import re
from pathlib import Path
import shutil


def probes(run,dest):
    raw=(dest/'session.rs').read_text()
    pattern=r'^pub fn (ses_\w+)\(.*\) -> Result<.*> \{$'
    names=re.findall(pattern,raw,re.M)
    assert names and len(names)==len(set(names))
    def change(m):
        return (m[0]+'\nif std::env::args().nth(1).as_deref()==Some("'+m[1]+'")'
                ' {return Ok(Default::default());}')
    (dest/'probe_bindings.rs').write_text(re.sub(pattern,change,raw,flags=re.M))
    shutil.copyfile('oracle/probe.rs',dest/'probe.rs')
    run('rustc','--edition=2021','probe.rs','-Lnative=.','-lstatic=session','-o','probe',cwd=dest)
    run(dest/'probe')
    for name in names:
        p=run(dest/'probe',name,allow=True)
        assert p.returncode and 'assertion' in p.stderr,(name,p.stderr)
    return names
