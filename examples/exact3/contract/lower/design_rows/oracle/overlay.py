from pathlib import Path
import shutil, os
here = Path(__file__).resolve().parent
def overlay(target, tree):
    if target.exists():
        shutil.rmtree(target/'contract/lower')
        shutil.copytree(tree/'contract/lower',target/'contract/lower')
    else:
        shutil.copytree(tree, target, symlinks=True, ignore=shutil.ignore_patterns('.git','target'))
    return target/'contract/lower/src'

def harvest(target,tree):
    src=overlay(target,tree)
    with (src/'lib.rs').open('a') as f:
        f.write('\n#[cfg(test)] mod design_harvest;\n')
    shutil.copyfile(here/'harvest.rs',src/'design_harvest.rs')
    shutil.copyfile(here/"adapter/view.rs",src/"dr_view.rs")
    with (src/"lib.rs").open("a") as f:
        f.write("\n#[cfg(test)] mod dr_view;\n")
    shutil.copyfile(here/"controls.rs",src/"dr_controls.rs")
    with (src/"lib.rs").open("a") as f:
        f.write("\n#[cfg(test)] mod dr_controls;\n")
    theme=src/'theme.rs'
    theme.write_text(theme.read_text().replace('mod inherit;', 'pub(crate) mod inherit;'))
    with (src/'theme/inherit.rs').open('a') as f:
        f.write('\n#[cfg(test)] pub(crate) mod harvester {\n'+(here/'inherit.rs').read_text()+'\n}\n')

def integrated(run,work,target,tree):
    from adapter.install import install
    folder=target/'dr_integrated'
    src=overlay(folder,tree)
    install(src)
    run("rustc","--edition=2024","--crate-type=rlib","--crate-name","dr_ffi","abi/rows.rs","-O","-L",".","-l","static=rows")
    flags=f"-L dependency={work} --extern dr_ffi={work}/libdr_ffi.rlib"
    os.environ["RUSTFLAGS"]=flags
    os.environ["RUSTDOCFLAGS"]=flags
    with (src/"lib.rs").open("a") as f:
        f.write("\nextern crate dr_ffi;\n")
    counts={}
    for package in ['contract-lower','exact-core-eval']:
        log=run('cargo','test','--offline','--locked','-p',package,cwd=folder)
        import re
        counts[package]=sum(map(int,re.findall(r'test result: ok. (\d+) passed',log)))
        print(package,counts[package],flush=True)
        assert counts[package]
    return counts
