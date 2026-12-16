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


def generated(run,dest):
    example=tree/'session/examples/launch_generated.rs'
    shutil.copyfile('oracle/generated.rs',example)
    os.environ['LAUNCH_ABI']=str(dest/'session.rs')
    try:
        run('cargo','rustc','--offline','--locked','-p','exact-session','--example','launch_generated',
            '--','-Copt-level=3',f'-Lnative={dest}','-lstatic=session',cwd=tree)
        counts=list(map(int,run(target/'debug/examples/launch_generated').stdout.split()))
        assert len(counts)==3 and min(counts)>0 and sum(counts)==1_000_000
        return dict(absent=counts[0],values=counts[1],errors=counts[2])
    finally:
        example.unlink()


def queue(run,dest):
    shutil.copyfile('oracle/queue.rs',dest/'queue.rs')
    run('rustc','--edition=2021','-Copt-level=3','queue.rs','-Lnative=.',
        '-lstatic=session','-o','queue',cwd=dest)
    added,removed,capacity=map(int,run(dest/'queue').stdout.split())
    assert added+removed==100_000 and 0<=added-removed<=capacity<=64
    return dict(added=added,removed=removed,capacity=capacity)
