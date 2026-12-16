import os
from pathlib import Path
import shutil

target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
tree = target / 'launch-reference'


def prepare():
    source = Path(os.environ['RUST_TREE']).resolve()
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(source, tree, symlinks=True, ignore=shutil.ignore_patterns('.git','target'))
    examples = tree / 'session/examples'
    examples.mkdir(exist_ok=True)
    shutil.copyfile('oracle/reference.rs', examples / 'launch_reference.rs')


if __name__ == '__main__':
    prepare()


def private(run,dest):
    lib = (Path(os.environ['RUST_TREE'])/'session/src/lib.rs').read_text()
    bodies = lib[lib.index('pub(crate) fn digest'):lib.index('pub enum Started')]
    bodies += lib[lib.index('fn identity(app:'):]
    (dest/'private_bodies.rs').write_text(bodies)
    shutil.copyfile('oracle/private.rs',dest/'private.rs')
    run('rustc','--edition=2021','private.rs','-o','private',cwd=dest)
    return run(dest/'private').stdout
