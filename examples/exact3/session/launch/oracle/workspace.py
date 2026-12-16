import os
from pathlib import Path
import shutil

target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
work = Path(os.environ['LAUNCH_WORK'])
tree = work / 'reference'


def prepare():
    source = Path(os.environ['RUST_TREE']).resolve()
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


def generated(run,dest,limit=1_000_000):
    example=tree/'session/examples/launch_generated.rs'
    shutil.copyfile('oracle/generated.rs',example)
    os.environ['LAUNCH_CLOSE']=str(Path('oracle/adapter/after.rs').resolve())
    os.environ['LAUNCH_VIEW']=str(Path('oracle/adapter/resolved.rs').resolve())
    os.environ['LAUNCH_ABI']=str(dest/'session.rs')
    try:
        run('cargo','rustc','--offline','--locked','-p','exact-session','--example','launch_generated',
            '--','-Copt-level=3',f'-Lnative={dest}','-lstatic=session',cwd=tree)
        counts=list(map(int,run(target/'debug/examples/launch_generated',str(limit)).stdout.split()))
        assert len(counts)==7 and counts[5]==limit and min(counts[:6])>0 and 0<counts[6]<=counts[3] and sum(counts[:3])==limit
        return dict(absent=counts[0],values=counts[1],errors=counts[2],bit_comparisons=counts[3]-counts[6],nan_comparisons=counts[6],edges=counts[4],after_close=counts[5])
    finally:
        example.unlink()


def queue(run,dest):
    shutil.copyfile('oracle/queue.rs',dest/'queue.rs')
    run('rustc','--edition=2021','-Copt-level=3','queue.rs','-Lnative=.',
        '-lstatic=session','-o','queue',cwd=dest)
    added,removed,capacity,visits=map(int,run(dest/'queue').stdout.split())
    assert added+removed==100_000 and 0<=added-removed<=capacity<=64
    assert visits>=1_000_000
    return dict(added=added,removed=removed,capacity=capacity,visits=visits)


def native_cases(run,dest,limit=1_000_000):
    results={}
    for name in ('bytes','streams','suite'):
        shutil.copyfile('oracle/'+name+'.rs',dest/(name+'.rs'))
        run('rustc','--edition=2021','-Copt-level=3',name+'.rs','-Lnative=.',
            '-lstatic=session','-o',name,cwd=dest)
        counts=list(map(int,run(dest/name,str(limit)).stdout.split()))
        if name=='suite':
            assert len(counts)==4 and min(counts)>0 and sum(counts)==limit
            results[name]=dict(published=counts[0],reused=counts[1],
                               collections=counts[2],preserved=counts[3])
            continue
        assert len(counts)==3 and min(counts)>0
        if name=='bytes':
            assert counts[0]==limit
            results[name]=dict(per_entry=counts[0],skipped=counts[1],collection=counts[2])
        else:
            assert sum(counts)==limit
            results[name]=dict(attached=counts[0],detached=counts[1],ordered=counts[2])
    return results


def overflow(run,dest):
    shutil.copyfile('oracle/overflow.rs',dest/'overflow.rs')
    shutil.copyfile('oracle/adapter/after.rs',dest/'after.rs')
    lib=(Path(os.environ['RUST_TREE'])/'session/src/cli.rs').read_text()
    sub=lib.split('fn edits_not_saved(')[1].split('let within =')[0].split('{',1)[1]
    (dest/'subtraction.rs').write_text('fn stock(left:&api::Ended)->usize {'+sub+'unanswered}')
    line=Path('oracle/adapter/line.rs').read_text()
    (dest/'advance.rs').write_text(line[line.index('if step.action'):line.index('next=step.next')])
    settings={}
    for checks,debug in [('yes','no'),('no','yes')]:
        run('rustc','--edition=2021','-Coverflow-checks='+checks,'-Cdebug-assertions='+debug,
            'overflow.rs','-Lnative=.','-lstatic=session','-o','overflow',cwd=dest)
        a,b=map(int,run(dest/'overflow').stdout.split())
        assert bool(a)==bool(b)==(checks=='yes')
        settings[checks]=dict(debug=debug,ended_panics=a,sequence_panics=b)
    return settings
