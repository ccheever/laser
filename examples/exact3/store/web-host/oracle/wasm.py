import shutil, re
from common import env, root, work, run, libraries

def wasm():
    target='wasm32-unknown-unknown'
    env['CARGO_PROFILE_RELEASE_PANIC']='abort'
    args=libraries(target)
    args+=['-Cpanic=abort','--crate-type=cdylib','-Clink-arg=--strip-debug','-Clink-arg=--compress-relocations']
    run('rustc',*args,'store/web-host/src/lib.rs','-o','original.wasm')
    run('clang','--target=wasm32','-ffreestanding','-DLASER_FREESTANDING','-ffp-contract=off','-O3','-c','abi/host.c','-o','host.o')
    run('rustc','--edition=2021','-O','-Cpanic=abort','--target',target,'--crate-type=rlib','--crate-name=kbridge','abi/host.rs','-o','libwasmbridge.rlib')
    for path in (root/'oracle/adapter').glob('*.rs'):
        shutil.copy(path,work/'store/web-host/src')
    run('rustc',*args,'store/web-host/src/lib.rs','--extern','kbridge=libwasmbridge.rlib','-Clink-arg=host.o','-o','adapted.wasm')
    env['CARGO_PROFILE_RELEASE_PANIC']='unwind'
