from pathlib import Path
import shutil,re,os
def copy_workspace(rust,w,run):
    # The output directory may itself sit inside the reference checkout.
    if w.exists(): return
    def ignore(root, names):
        return [name for name in names if name in ('target','.git')
                or (Path(root)/name).resolve()==Path(os.environ['CARGO_TARGET_DIR'])]
    shutil.copytree(rust,w,symlinks=True,ignore=ignore)
def link(d,run):
    run('clang','-O3','-fPIC','-std=c11','-ffp-contract=off','-fstack-usage','-c',d/'port.c','-o',d/'port.o')
    run(os.environ.get('AR','ar'),'rcs',d/'libport.a',d/'port.o')
def integrate(d,rust,rel,pkg,dependent,run):
    w=d/'workspace'
    copy_workspace(rust,w,run)
    root=w/rel
    src=root/'src'
    for f in Path('oracle/adapter').glob('*.rs'):
        shutil.copyfile(f,src/f.name)
    shutil.copyfile(d/'port.rs',src/'bindings.rs')
    original=(rust/rel/'src/lib.rs').read_text()
    if '\n#[cfg(test)]\n' in original:
        with (src/'lib.rs').open('a') as f:
            f.write(original[original.rindex('\n#[cfg(test)]\n'):])
    (root/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native='+str(d)+'");println!("cargo:rustc-link-lib=static=port");}\n')
    results={}
    for name in (pkg,dependent):
        log=run('cargo','test','--offline','--locked','--no-fail-fast','-p',name,'--','--test-threads=1',cwd=w,expect=None)
        (d/(name+'.log')).write_text(log)
        counts=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
        results[name]=dict(zip(('passed','failed','ignored'),map(sum,zip(*[map(int,row) for row in counts]))))
        results[name]['errors']=[s for s in log.splitlines() if s.startswith('error') or 'panicked at' in s or s.strip().startswith(('left:','right:'))]
        print(name,results[name],flush=True)
    return results
