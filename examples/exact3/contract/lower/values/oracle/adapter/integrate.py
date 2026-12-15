"""Compile generated bindings once, then run both suites with the same overlay."""
from pathlib import Path
import os, re, shutil, sys
from install import install

def integrate(tree,work,run):
    overlay=work/'adapted'
    if not overlay.exists():
        shutil.copytree(tree,overlay,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    lower=overlay/'contract/lower/src'
    shutil.rmtree(lower)
    shutil.copytree(tree/'contract/lower/src',lower)
    install(lower)
    run('bindings','rustc','--edition=2024','--crate-type=rlib','--crate-name','cl_ffi',
        'abi/values.rs','-O','-L','.','-l','static=values','-o','libcl_ffi.rlib',rung=3)
    flags=f'-L dependency={work} --extern cl_ffi={work}/libcl_ffi.rlib'
    os.environ.update(RUSTFLAGS=flags,RUSTDOCFLAGS=flags,RUST_TEST_THREADS='2')
    results={}
    for package in ['contract-lower','exact-core-eval']:
        trace=work/(package+'.trace')
        trace.unlink(missing_ok=True)
        os.environ['CL_VALUES_TRACE']=str(trace)
        log=run(package,'cargo','test','--offline','--locked','-p',package,cwd=overlay,rung=3)
        results[package]=counts(log)
        assert trace.exists(),package+' did not reach K'
        results[package]['calls']=sorted(set(trace.read_text().splitlines()))
        print(results[package],flush=True)
    return results

def counts(log):
    rows=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
    assert rows and sum(int(t[0]) for t in rows)>0
    return dict(zip(('passed','failed','ignored'),(sum(map(int,c)) for c in zip(*rows))))
