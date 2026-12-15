from pathlib import Path
import lzma

def binding(command,folder,rust):
    lib=folder/'liblists_k.rlib'
    command('rustc','--edition=2024','--crate-type=rlib','--crate-name=lists_k','-Copt-level=3',
            folder/'lists.rs',f'-Lnative={folder}','-lstatic=lists','-o',lib,cwd=rust)
    return f'--extern=lists_k={lib}'

def bench(command,core,folder,rust):
    (folder/'cases').write_bytes(lzma.decompress(Path('oracle/vectors.xz').read_bytes()))
    command('rustc',*core.rust(),binding(command,folder,rust),Path('oracle/bench.rs').resolve(),'-o',folder/'bench',cwd=rust)
    print('normalize_512_sweeps,pair,rust_ns,rust_kib,k_ns,k_kib,control_ns,control_kib')
    for i in range(7):
        order=['rust','k'] if i%2==0 else ['k','rust']
        row={key:command(folder/'bench',key).strip() for key in order+['control']}
        print('normalize_512_sweeps',i,row['rust'],row['k'],row['control'],sep=',')
