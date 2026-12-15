from adapter.install import instrument
from adapter.trace import required
import re,os,subprocess
from pathlib import Path

def verify(work):
    body=instrument((work/'abi/hooks.rs').read_text())
    entries=required()
    for name in sorted(entries):
        start=body.index('{',body.index('pub fn '+name+'('))+1
        body=body[:start]+f'\nif std::env::var("HOOK_SKIP").as_deref()==Ok("{name}") {{ return Ok(Default::default()); }}'+body[start:]
    (work/'skip_bindings.rs').write_text(body)
    subprocess.run(['rustc','--edition=2021','-O','oracle/skip.rs','-L',work,'-lstatic=hooks','-o',work/'skip'],check=True)
    direct=work/'direct.calls'
    direct.write_text('')
    subprocess.run([work/'skip'],check=True,env=dict(os.environ,HOOK_CALLS=str(direct)))
    for name in sorted(entries):
        result=subprocess.run([work/'skip'],env=dict(os.environ,HOOK_SKIP=name),capture_output=True)
        assert result.returncode and b'panicked' in result.stderr,name
    return sorted(entries)

if __name__=='__main__':print(verify(Path(os.environ['TMPDIR'])))
