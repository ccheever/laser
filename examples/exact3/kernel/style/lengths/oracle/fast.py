"""Replay the frozen vectors on Wasm for a small fault before the full suite."""
from pathlib import Path
import hashlib, json, os, subprocess, sys
import run as group

def program():
    return group.code()+'\n'+group.tests()

def attempt(path,source):
    path.write_text(source)
    wasm=path.with_suffix('.wasm')
    command=[os.environ['LASER'],'build',str(path),'--lean','--target=wasm32','-o',str(wasm),'--json']
    built=json.loads(subprocess.check_output(command))
    assert built['ok'] and built['verification_mode']=='lean4'
    result=subprocess.run(['node','oracle/wasm.mjs',wasm],capture_output=True,timeout=45)
    if result.returncode:
        # Distinguish an assertion against a Rust answer from a broken build.
        message=result.stderr.decode()
        assert 'laser_test_' in message,message
        return False
    assert len(json.loads(result.stdout))>0
    return True

if __name__=='__main__':
    dest=Path(os.environ['KMUTATE_ROOT'])/'lengths_mutation.lsrk'
    sys.exit(0 if attempt(dest,program()) else 1)
