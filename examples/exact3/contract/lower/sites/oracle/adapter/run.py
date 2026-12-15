"""Install generated K bindings and forwarding methods in a disposable tree."""
from pathlib import Path
import os, re, shutil, subprocess

here = Path(__file__).resolve().parent

def integrate(work,run):
    tree = Path(os.environ['RUST_TREE']).resolve()
    overlay = work/'overlay'
    if overlay.exists():
        shutil.rmtree(overlay)
    shutil.copytree(tree,overlay,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    lower = overlay/'contract/lower/src'
    os.environ.update(CL_SITES_LIB=str(work), RUSTC_WRAPPER=str(here/'wrapper.py'),
                      RUSTDOCFLAGS=f'-L dependency={work} --extern cl_ffi={work}/libcl_ffi.rlib')
    run('ffi','rustc','--crate-name','cl_ffi','--crate-type=rlib','--edition=2024',
        '-O','abi/sites.rs','-L','.','-l','static=sites')
    install(lower)
    os.environ['RUST_TEST_THREADS']='2'
    results = {}
    for package in ('contract-lower','contract'):
        trace = work/(package+'.trace')
        trace.unlink(missing_ok=True)
        os.environ['CL_SITES_TRACE']=str(trace)
        command = ['cargo','test','--offline','--locked','-p',package]
        log = run(package,*command,cwd=overlay)
        tests = re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
        passed,failed,ignored = [sum(map(int,x)) for x in zip(*tests)]
        assert passed and not failed and trace.exists()
        results[package] = dict(command=' '.join(command), passed=passed, failed=failed,
                                ignored=ignored, reached=trace.read_text())
        print(package,results[package],flush=True)
    return results

def install(lower):
    sites = lower/'sites.rs'
    old = sites.read_text()
    types = old[:old.index('impl CaptureSites')] + old[old.index('#[derive(Default, Debug, Clone)]'):old.index('impl Origin')]
    tests = old[old.index('#[cfg(test)]\n#[path'):]
    sites.write_text(types+(here/'sites.rs').read_text()+'\nimpl Sites {\n'+(here/'regions.rs').read_text()+'\n}\n'+tests)
