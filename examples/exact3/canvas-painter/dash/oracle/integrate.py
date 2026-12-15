import os,re,shutil
from pathlib import Path

def overlay(rust,work):
    tree=work/'workspace'
    tree.mkdir()
    for item in rust.iterdir():
        if item.name=='canvas-painter':
            shutil.copytree(item,tree/item.name)
        elif item.name not in ('.git','target'):
            (tree/item.name).symlink_to(item)
    return tree

def integrated(run,rust,work,src,evidence):
    tree=overlay(rust,work)
    ad=src/'oracle/adapter'
    dest=tree/'canvas-painter/dash/src'
    for f in ('cursor','dash','measure','lib'):
        shutil.copyfile(ad/(f+'.rs'),dest/(f+'.rs'))
    for f in dest.glob('*_tests.rs'):
        assert f.read_bytes()==(rust/'canvas-painter/dash/src'/f.name).read_bytes()
    os.environ['DASH_ABI']=str(work/'testabi/unit.rs')
    run(3,'rustc','--crate-name=dash_k','--crate-type=rlib','--edition=2021',ad/'binding.rs','-L',work,'-lstatic=unit')
    os.environ.update(RUSTFLAGS=f'--extern dash_k={work}/libdash_k.rlib -L {work}',
                      RUSTDOCFLAGS=f'--extern dash_k={work}/libdash_k.rlib -L {work}',
                      DASH_TRACE='1',CARGO_TARGET_DIR=str(work/'target'))
    for pkg,expected in [('exact-canvas-painter-dash',32),('exact-canvas-painter',51)]:
        log=run(3,'cargo','test','--offline','--locked','-p',pkg,'--','--show-output','--test-threads=2',cwd=tree)
        (work/(pkg+'.log')).write_text(log)
        passed=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',log)))
        calls=log.count('DashUnit.cut returned')
        print(pkg,passed,calls)
        assert passed==expected and calls>0
        evidence['rungs']['3'][-1].update(passed=passed,cut_calls=calls)
