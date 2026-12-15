from work import *

def bindings():
    lib=OUT/'libobserve_k.rlib'
    run('rustc','--edition=2024','--crate-type=rlib','--crate-name=observe_k','-Copt-level=3',
        'observe.rs',f'-Lnative={OUT}','-lstatic=observe','-o',lib)
    return f'-Ldependency={OUT} --extern=observe_k={lib}'

def integrated():
    work=workspace('integrated')
    src=work/'layout/api/src/incremental'
    u=src/'unfinished.rs'
    u.write_text(u.read_text().split('impl<T:')[0]+Path('oracle/adapter/guards.rs').read_text().replace('FLAGS',Path('oracle/flags.rs').read_text()))
    with (src.parent/'incremental.rs').open('a') as f:
        f.write('\npub(crate) use unfinished::obs_allowed;\n')
    flags=bindings()
    env={'RUSTFLAGS':flags,'RUSTDOCFLAGS':flags}
    return [suite(work,name,env) for name in ['exact-layout','exact-layout-grid']]
