"""Run in a kmutate copy. No Cargo builds or reference tree required."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from ops import opcode_test


def replay(out, owner):
    core = ['vendor/plan/records.lsrk', 'opcode.lsrk', 'machine.lsrk']
    parts = core + (['owner.lsrk'] if owner else ['oracle/replay.lsrk', 'oracle/limits.lsrk'])
    path = out/'mutation.lsrk'
    path.write_text('\n'.join(Path(p).read_text() for p in parts))
    if not owner:
        with path.open('a') as stream:
            stream.write('\n'+opcode_test())
    build = [os.environ['LASER'], 'build', path, '--lean', '--dev']
    if owner:
        subprocess.run(build+['--owner', 'VmMachine', '--emit-abi', out/'abi',
                              '--static-lib', out/'libvm.a'], check=True)
        os.environ['VM_BINDINGS'] = str(out/'abi/mutation.rs')
        subprocess.run(['rustc', '--edition=2021', 'oracle/owner.rs', '-L', out,
                        '-lstatic=vm', '-o', out/'owner'], check=True)
        subprocess.run([out/'owner'], check=True)
    else:
        subprocess.run(build+['--target=wasm32', '-o', out/'vm.wasm'], check=True)
        subprocess.run(['node', 'oracle/wasm.js', out/'vm.wasm', 'oracle/packets.bin', 'private'], check=True)


if __name__ == '__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as work:
        replay(Path(work), sys.argv[1] == 'owner.lsrk')
