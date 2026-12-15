"""Probe precedence using the same operations on the original and the adapter."""
import os,subprocess
from stock import P,base,crate,overlay

def guard(label,commands):
    lib=crate/'src/lib.rs'
    code=lib.read_text()
    dest=base/(label+'-guard.txt')
    dest.unlink(missing_ok=True)
    cmd='cargo test --locked --offline -p exact-partition-writer --lib -- --exact pw_guard_probe'
    commands.append(cmd+' ('+label+')')
    try:
        lib.write_text(code+P('oracle/guard.rs').read_text())
        with (base/(label+'-guard.log')).open('w') as stream:
            subprocess.run(cmd.split(),check=True,cwd=overlay,env=dict(os.environ,PW_GUARD=str(dest)),
                           stdout=stream,stderr=subprocess.STDOUT)
        return dest.read_text()
    finally:
        lib.write_text(code)
