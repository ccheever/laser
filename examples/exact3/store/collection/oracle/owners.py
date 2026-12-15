"""Check the native owner methods outside the application adapter."""
import shutil
from pathlib import Path


def replay(native,run):
    src=native/'owners.rs'
    shutil.copyfile('oracle/owners.rs',src)
    binary=native/'owners'
    run('rustc','--edition=2021',src,'-L',native,'-l','static=writes','-l','static=spans','-o',binary)
    run(binary)


def fault(laser,spans,writes,run):
    native=Path('owner_check')
    native.mkdir(exist_ok=True)
    for body,name,owner in [(spans,'spans','ColSpans'),(writes,'writes','ColWrites')]:
        path=native/(name+'.lsrk')
        path.write_text(body)
        run(laser,'build',path,'--owner',owner,'--release','--lean','--emit-abi',native,
            '--static-lib',native/('lib'+name+'.a'))
    replay(native,run)
