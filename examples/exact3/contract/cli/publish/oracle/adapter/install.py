import hashlib, os, shutil, subprocess
from pathlib import Path

def install(root,work,tree,rust,run):
    adapters=root/'oracle/adapter'
    lib=work/'libcli_k.rlib'
    link=['-L','native=.', '-l','static=publisher']
    run(3,'bindings',['rustc','--edition=2024','--crate-name','cli_k','--crate-type','rlib','-O','abi/publisher.rs',*link,'-o',lib])
    shutil.copyfile(adapters/'path.rs',work/'path.rs')
    run(3,'path_constant',['rustc','--edition=2024','-O','path.rs',*link,'-o','path'])
    run(3,'emit_constant',['./path'])
    for module in ['surface','reach','publication']:
        rel='contract/cli/src/'+module+'.rs'
        ref=(rust/rel).read_text()
        path=adapters/(module+'.rs')
        if not path.exists(): continue
        tests=ref[ref.index('#[cfg(test)]\nmod tests {'):] if '#[cfg(test)]\nmod tests {' in ref else ''
        code=path.read_text()
        (tree/rel).write_text(code+'\n// '+hashlib.sha256(lib.read_bytes()).hexdigest()+'\n'+tests)
    os.environ.update(CLI_WORK=str(work),RUSTC_WRAPPER=str(root.parent/'oracle/adapter/compiler.py'),
        RUSTDOCFLAGS='-L dependency='+str(work)+' --extern cli_k='+str(lib))
