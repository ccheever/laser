from pathlib import Path
import os, sys, re, shutil, subprocess
from install import install

def generate(work,tree,lib):
    os.environ['VOCAB_ABI']=str(lib)
    driver=Path(__file__).with_name('generate.rs')
    subprocess.run(['rustc','--edition=2021',driver,'-L',work,'-l','static=vocabulary','-o',work/'generate'],check=True)
    with (work/'vocab.rs').open('w') as out:
        subprocess.run([work/'generate',tree/'contract/lower/src/tags.rs'],stdout=out,check=True)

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
    here=Path(__file__).resolve().parent
    shutil.copyfile(here/'build.rs',lower/'build.rs')
    generate(work,tree,lib)
    os.environ.update(CL_VOCAB_BINDINGS=str(lib),CL_VOCAB_DIR=str(work))
    results={}
    for pkg in ['contract-lower','exact-core-eval']:
        cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',pkg]
        logfile=work/(pkg+'.log')
        with logfile.open('w') as f:
            r=subprocess.run(cmd,cwd=base,stdout=f,stderr=subprocess.STDOUT)
        text=logfile.read_text()
        passed=sum(map(int,re.findall(r'test result: \w+\. (\d+) passed',text)))
        failed=sum(map(int,re.findall(r' (\d+) failed;',text)))
        ignored=sum(map(int,re.findall(r' (\d+) ignored;',text)))
        results[pkg]=dict(command=' '.join(cmd),status=r.returncode,passed=passed,
                          failed=failed,ignored=ignored)
        print(pkg,r.returncode,passed,text[-500:],flush=True)
    return results

if __name__=='__main__':
    import json
    w=Path(sys.argv[1]).resolve()
    result=integrated(w,Path(os.environ['RUST_TREE']).resolve(),Path(sys.argv[2]).resolve())
    (w/'integration.json').write_text(json.dumps(result))
    sys.exit(any(r['status'] or not r['passed'] for r in result.values()))
