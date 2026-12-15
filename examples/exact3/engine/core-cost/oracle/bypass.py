"""Negative controls. Each must reach the intended call, then fail."""
from pathlib import Path
import os, re, subprocess

w=Path(os.environ["CC_WORK"])
crate=w/"adapter/engine/core-cost"
bindings=(w/"abi/library.rs").read_text()
body=re.compile(r'(?m)^    let mut out_ret = .*?;\s*let st = unsafe \{ (laser_\w+)\(.*?\};\s*LaserError::from_status\(st\)\?;\s*Ok\(out_ret\)')
runtime,count=body.subn('''    if std::env::var_os("CC_DEFAULTS").is_some() {
        Ok(Default::default())
    } else {
        Err(LaserError::Fail(9165))
    }''',bindings)
assert count>0 and 'let st = unsafe' not in runtime, count
(w/'no_calls.rs').write_text(runtime)
for target,code in [('build',9166),('source',9167)]:
    name='laser_cc_'+target
    assert sum(m[1]==name for m in body.finditer(bindings))==1
    fault=body.sub(lambda m: f'    Err(LaserError::Fail({code}))' if m[1]==name else m[0],bindings)
    (w/f'no_{target}.rs').write_text(fault)

def check(label,verb,args,feature="bypass",code=9165,defaults=False):
    env=os.environ.copy()
    env['RUSTC_WRAPPER']=str(Path("oracle/link.sh").resolve())
    env.pop("CC_DEFAULTS",None)
    if defaults: env["CC_DEFAULTS"]="1"
    cmd=['cargo',verb,'--offline','--locked','-p','exact-core-cost','--features',feature,*args]
    p=subprocess.run(cmd,cwd=crate,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    log=w/f'bypass.{label}.log'
    log.write_bytes(p.stderr+p.stdout)
    text=log.read_text(errors='replace')
    assert "error: could not compile" not in text, log
    if verb=="run": assert "Running " in text, log
    if defaults:
        assert p.returncode!=0 or p.stdout!=Path("oracle/vectors.txt").read_bytes(), log
    else:
        assert p.returncode!=0 and f"Fail({code})" in text, log
        if verb=="test": assert "test result: FAILED" in text, log
        if verb=="build": assert "failed to run custom build command" in text, log
    print(label,"rejected",feature,"defaults" if defaults else f"Fail({code})",flush=True)

print(count,"generated runtime bindings replaced",flush=True)
check("cc_vectors","run",["--example","cc_vectors"],defaults=True)
check("suite","test",["--no-fail-fast","--tests","--","--test-threads=1"])
for line in (w/"adapter.examples").read_text().splitlines():
    name,status=line.split()
    assert status=="passed"
    check(name,"run",["--example",name]+(["--","baseline"] if name=="launch_core" else []))
check("build","build",["--lib"],"bypass-build",9166)
check("source","build",["--lib"],"bypass-source",9167)
