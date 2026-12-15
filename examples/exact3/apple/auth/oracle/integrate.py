import os, platform, re, shutil
from pathlib import Path
from prepare import work, tree, overlay

def integrate(run, report):
    crate=overlay('integrated')
    dest=crate/'src'
    shutil.rmtree(dest)
    shutil.copytree('oracle/adapter',dest)
    native=(tree/'apple/auth/src/security.rs').read_text()
    bridge=dest/'security.rs'
    bridge.write_text(native[:native.index('fn status(')]+bridge.read_text()+'\n'+native[native.index('#[cfg(test)]\nmod tests'):])
    (crate/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native={}",std::env::var("AA_LIB").unwrap());println!("cargo:rerun-if-changed={}/libaa.a",std::env::var("AA_LIB").unwrap());}\n')
    for p in (tree/'apple/auth/tests').rglob('*.rs'):
        assert (crate/p.relative_to(tree/'apple/auth')).read_bytes()==p.read_bytes()
    info=report['rung3']
    if platform.system()=='Darwin':
        tools=work/'swift'
        tools.mkdir(exist_ok=True)
        os.environ['AA_XCRUN']=shutil.which('xcrun')
        shutil.copy('oracle/limit_swift.py',tools/'xcrun')
        os.environ['PATH']=str(tools)+os.pathsep+os.environ['PATH']
    for package in ['exact-apple-auth','exact-apple-account-origin']:
        args=['cargo','test','--config','profile.dev.package."*".opt-level=0','--config','profile.dev.debug=0','--locked','--offline','-p',package]
        if platform.system()=='Darwin':
            args+=['--','--include-ignored','--test-threads=1']
        output=run(*args,cwd=crate)
        (work/(package+'.log')).write_text(output)
        tests = re.findall(r'^test (\S+) \.\.\. ok$',output,re.M)
        assert tests and len(tests)==sum(map(int,re.findall(r'test result: ok\. (\d+) passed',output))),output[-1500:]
        info[package]=dict(passed=len(tests),cases=tests)
