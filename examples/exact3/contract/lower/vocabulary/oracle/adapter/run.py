from pathlib import Path
import os, sys, re, shutil, subprocess
from install import install

def integrated(work,tree,lib):
    base=work/'integrated'
    base.mkdir(exist_ok=True)
    # Only the lower crate is changed. Reuse read-only siblings at their original paths.
    for directory in (Path('.'),Path('contract')):
        (base/directory).mkdir(exist_ok=True)
        for p in (tree/directory).iterdir():
            rel=p.relative_to(tree)
            dest=base/rel
            if str(rel) in ['.git','target','contract','contract/lower']: continue
            if not dest.exists() and not dest.is_symlink(): dest.symlink_to(p)
    lower=base/'contract/lower'
    if lower.exists(): shutil.rmtree(lower)
    shutil.copytree(tree/'contract/lower',lower,symlinks=True)
    install(lower/'src')
    with (lower/'src/lib.rs').open('a') as f:
        f.write('\nextern crate cl_ffi;\n')
    build=lower/'build.rs'
    build.write_text(build.read_text().replace('fn main() {','''fn main() {
    let dir=std::env::var("OUT_DIR").unwrap();
    let bindings=std::env::var("CL_VOCAB_BINDINGS").unwrap();
    println!("cargo:rerun-if-changed={bindings}");
    assert!(std::process::Command::new(std::env::var_os("RUSTC").unwrap())
        .args(["--edition=2021","--crate-type=rlib","--crate-name=cl_ffi","--out-dir",&dir,&bindings])
        .status().unwrap().success());
    println!("cargo:rustc-link-search=dependency={dir}");
    println!("cargo:rustc-link-search=native={}",std::env::var("CL_VOCAB_DIR").unwrap());
    println!("cargo:rustc-link-lib=static=vocabulary");
    println!("cargo:rerun-if-changed={}/libvocabulary.a",std::env::var("CL_VOCAB_DIR").unwrap());'''))
    os.environ.update(CL_VOCAB_BINDINGS=str(lib),CL_VOCAB_DIR=str(work))
    results={}
    for pkg in ['contract-lower','exact-core-eval']:
        cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',pkg]
        logfile=work/(pkg+'.log')
        with logfile.open('w') as f:
            r=subprocess.run(cmd,cwd=base,stdout=f,stderr=subprocess.STDOUT)
        text=logfile.read_text()
        passed=sum(map(int,re.findall(r'test result: \w+\. (\d+) passed',text)))
        results[pkg]=dict(command=' '.join(cmd),status=r.returncode,passed=passed)
        print(pkg,r.returncode,passed,text[-500:],flush=True)
    return results

if __name__=='__main__':
    import json
    w=Path(sys.argv[1]).resolve()
    result=integrated(w,Path(os.environ['RUST_TREE']).resolve(),Path(sys.argv[2]).resolve())
    (w/'integration.json').write_text(json.dumps(result))
    sys.exit(any(r['status'] or not r['passed'] for r in result.values()))
