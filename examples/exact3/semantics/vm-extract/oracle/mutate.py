"""Replay the fixed packets with no Cargo, Wasm toolchain or reference tree."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from ops import opcode_test


def portable_binary(out, source, run, mode='--dev'):
    unit = out/'replay.lsrk'
    unit.write_text(source)
    run(os.environ['LASER'], 'build', unit, '--lean', mode, '--emit-abi', out/'abi',
        '--static-lib', out/'libvm.a')
    binary = out/'check-replay'
    run('cc', '-std=c11', '-I', out/'abi', 'oracle/replay.c', out/'libvm.a', '-o', binary)
    return binary


def run(*cmd):
    subprocess.run(cmd, check=True)


def replay(out, owner, mode):
    core = ['vendor/plan/records.lsrk', 'opcode.lsrk', 'machine.lsrk']
    parts = core + (['owner.lsrk'] if owner else ['oracle/replay.lsrk', 'oracle/limits.lsrk'])
    source = '\n'.join(Path(p).read_text() for p in parts)
    if not owner:
        run(portable_binary(out, source+'\n'+opcode_test(), run, mode))
        return
    unit = out/'mutation.lsrk'
    unit.write_text(source)
    run(os.environ['LASER'], 'build', unit, '--lean', mode, '--owner', 'VmMachine',
        '--emit-abi', out/'abi', '--static-lib', out/'libvm.a')
    os.environ['VM_BINDINGS'] = str(out/'abi/mutation.rs')
    run('rustc', '--edition=2021', 'oracle/owner.rs', '-L', out, '-lstatic=vm', '-o', out/'owner')
    run(out/'owner')


if __name__ == '__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as work:
        replay(Path(work), sys.argv[1] == 'owner.lsrk', sys.argv[2])
