def harness(oracle,abi):
    import shutil
    src=abi/'src'
    path=src/'lib.rs'
    code=path.read_text().split('#[cfg(test)]\nmod socket_tests;')[0]
    path.write_text(code+'\n#[cfg(test)]\n#[path="harvest/mod.rs"]\nmod harvest;\n')
    dst=src/'harvest'
    dst.mkdir(exist_ok=True)
    shutil.copy(oracle/'harvest.rs',dst/'mod.rs')
    shutil.copy(oracle/'adapter/fields.rs',dst)
    shutil.copy(oracle/'extra.rs',dst)

def install(oracle,abi,work):
    import os,shutil
    for p in (oracle/'adapter').glob('*.rs'):
        shutil.copy(p,abi if p.name=='build.rs' else abi/'src')
    os.environ.update(LABI_BINDINGS=str(work/'bindings/logic.rs'),LABI_OWNER=str(work/'owner/state.rs'),LABI_LIBS=str(work))
