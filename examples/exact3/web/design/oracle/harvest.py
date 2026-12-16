from stage import root, work
import os, shutil, subprocess
from pathlib import Path
tree=__import__('pathlib').Path(os.environ['RUST_TREE']).resolve()
def harvest():
    tokens=(tree/'web/src/tokens.rs').read_text()
    from shape import harvest_shape
    yield "shape",harvest_shape(tokens)
    (work/'private.rs').write_text(tokens[tokens.index('pub(crate) fn retained'):tokens.index('type StoredScripts')])
    (work/'methods.rs').write_text(tokens[:tokens.index('#[derive(Clone)]\nstruct Shape')]+tokens[tokens.index('fn with_dial_range('):tokens.index('#[cfg(test)]\n#[test]')])
    shutil.copyfile(root/'oracle/adapter/verdict.rs',work/'verdict.rs')
    for src in ['check_owned.rs','adapter/storage.rs','adapter/pages.rs']:
        shutil.copyfile(root/'oracle'/src,work/Path(src).name)
    shutil.copyfile(root/'oracle/streams.rs',work/'streams.rs')
    shutil.copyfile(root/'oracle/adapter/messages.rs',work/'messages.rs')
    for name in ('retained','vectors'):
        shutil.copyfile(root/f'oracle/{name}.rs',work/f'{name}.rs')
        subprocess.run(['rustc','--edition=2021','-O','--extern','design=libdesign.rlib','--extern','design_storage=libdesign_storage.rlib',name+'.rs'],cwd=work,check=True)
        yield name,subprocess.check_output(['./'+name],cwd=work)
if __name__=='__main__':
    import storage
    storage.build()
    for name,data in harvest():
        (root/f'oracle/{name}.tsv').write_bytes(data)
