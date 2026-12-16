"""Build the K view index owner and replay it against the pinned views.rs index."""
import os, subprocess, sys
from pathlib import Path as P

def reference(views):
    code=views.read_text()
    a=code.index('#[derive(Eq)]\npub(super) struct ViewKey')
    b=code.index('impl<V: ViewStorage> Session<V> {')
    return code[a:b]

def build(laser, work):
    work.mkdir(parents=True, exist_ok=True)
    return [laser,'build',P('slots.lsrk').resolve(),'--owner','GsViewSlots','--release','--lean',
            '--emit-abi',work/'abi','--static-lib',work/'libslots.a','--json']

def replay(rust, work):
    (work/'reference.rs').write_text(reference(rust/'session/src/views.rs'))
    exe=work/'slots'
    subprocess.run(['rustc','--edition=2021','-Adead_code','-Copt-level=1','-Cdebug-assertions=on','-Coverflow-checks=on',
                    P('oracle/slots.rs').resolve(),'-L',f'native={work}','-lstatic=slots','-o',exe],
                   check=True,env={**os.environ,'SLOTS_WORK':str(work)})
    return subprocess.run([exe],check=True,text=True,stdout=subprocess.PIPE).stdout.strip()

def digest(rust):
    """What a recorded sweep of slots.lsrk was computed on."""
    import hashlib
    pin=os.environ.get('K_PIN') or os.environ['LASER_PIN']
    parts=[P('slots.lsrk').read_text(),P('oracle/slots.rs').read_text(),P(__file__).read_text(),
           reference(rust/'session/src/views.rs'),pin]
    return hashlib.sha256('\0'.join(parts).encode()).hexdigest()

if __name__=='__main__':
    r=P(os.environ['RUST_TREE']).resolve()/'game'
    if '--hash' in sys.argv:
        print(digest(r))
        sys.exit(0)
    work=P(sys.argv[1]).resolve()
    subprocess.run(build(os.environ['LASER'],work),check=True,stdout=subprocess.DEVNULL)
    print(replay(r, work))
