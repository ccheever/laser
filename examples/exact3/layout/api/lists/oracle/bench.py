from pathlib import Path
import lzma
import os
import sys
import tempfile

def sample(folder, key):
    # Both Darwin and Linux return per-child resource usage from wait4.
    # Darwin reports bytes, Linux reports KiB.
    with tempfile.TemporaryFile(dir=folder) as target:
        pid = os.posix_spawn(str(folder/'bench'), ['bench', key], os.environ,
                             file_actions=[(os.POSIX_SPAWN_DUP2, target.fileno(), 1)])
        _, status, usage = os.wait4(pid, 0)
        if status:
            raise RuntimeError(f'{key} benchmark exited with status {status}')
        target.seek(0)
        ns = int(target.read())
        kib = usage.ru_maxrss // (1024 if sys.platform == 'darwin' else 1)
        return f'{ns},{kib}'


def binding(command,folder,rust):
    lib=folder/'liblists_k.rlib'
    command('rustc','--edition=2024','--crate-type=rlib','--crate-name=lists_k','-Copt-level=3',
            folder/'lists.rs',f'-Lnative={folder}','-lstatic=lists','-o',lib,cwd=rust)
    return f'--extern=lists_k={lib}'

def bench(command,core,folder,rust):
    (folder/'cases').write_bytes(lzma.decompress(Path('oracle/vectors.xz').read_bytes()))
    command('rustc',*core.rust(),'-Cembed-bitcode=yes','-Clto=thin',binding(command,folder,rust),Path('oracle/bench.rs').resolve(),'-o',folder/'bench',cwd=rust)
    os.chdir(folder)
    print('normalize_512_sweeps,pair,rust_ns,rust_kib,k_ns,k_kib,control_ns,control_kib')
    for i in range(7):
        order=['rust','k'] if i%2==0 else ['k','rust']
        row={key:sample(folder,key) for key in order+['control']}
        print('normalize_512_sweeps',i,row['rust'],row['k'],row['control'],sep=',')
