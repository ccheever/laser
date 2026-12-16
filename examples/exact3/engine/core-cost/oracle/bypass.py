"""Negative controls. Each must reach the intended call, then fail."""
from pathlib import Path
import os, re, subprocess, sys

w=Path(os.environ["CC_WORK"])
crate=w/"adapter/engine/core-cost"
bindings=(w/"abi/library.rs").read_text()
body=re.compile(r'(?m)^    let mut out_ret = .*?;\s*let st = unsafe \{ (laser_\w+)\(.*?\};\s*LaserError::from_status\(st\)\?;\s*Ok\(out_ret\)')
fallback='''    if std::env::var_os("CC_DEFAULTS").is_some() {
        Ok(Default::default())
    } else {
        Err(LaserError::Fail(9165))
    }'''
runtime,count=body.subn(fallback,bindings)
assert count>0 and 'let st = unsafe' not in runtime, count
# Run the same tests with a single entry disabled, too. Every other
# wrapper forwards its original arguments to the real implementation.
def isolate(m):
    return ('    if let Some(disabled_entry)=std::env::var_os("CC_ONLY") {\n'
            '        if disabled_entry=="'+m[1]+'" { return Err(LaserError::Fail(9165)) }\n'
            +m[0]+'\n    } else {\n'+fallback+'\n    }')
isolated=body.sub(isolate,bindings)
(w/'no_calls.rs').write_text(isolated)
for target,code in [('build',9166),('source',9167)]:
    name='laser_cc_'+target
    assert sum(m[1]==name for m in body.finditer(bindings))==1
    fault=body.sub(lambda m: f'    Err(LaserError::Fail({code}))' if m[1]==name else m[0],bindings)
    (w/f'no_{target}.rs').write_text(fault)

def check(label,verb,args,feature="bypass",code=9165,defaults=False,only=None):
    env=os.environ.copy()
    env['RUSTC_WRAPPER']=str(Path("oracle/link.sh").resolve())
    env.pop("CC_DEFAULTS",None)
    env.pop("CC_ONLY",None)
    if only: env["CC_ONLY"]="laser_"+only
    if only=="cc_digits": env["EXACT_NOTES_ROWS"]="0"*256+"3"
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

for suite,entries in [
    ('judge',sorted(set(re.findall(r'\b(cc_\w+)\(',Path('oracle/adapter/judge.rs.inc').read_text()))
                    | {'cc_judge','cc_verdict','cc_reading_of','cc_phase','cc_row','cc_target','cc_row_name'})),
    ('notes',['cc_settle','cc_enqueue','cc_oldest','cc_release','cc_note','cc_structure','cc_side']),
    ('classes' if sys.platform=='darwin' else 'cc_portable',['cc_probes','cc_first_hit']),
    ('cc_capture',['cc_plan','cc_advance','cc_capture_event','cc_root']),
    ('admission',['cc_missing']),
    ('counted',['cc_counts']),
]:
    for entry in entries:
        args=['--test',suite,'--','--test-threads=1']
        if suite=='counted': args.extend(['--ignored','--exact','rows_counted_work'])
        check(entry,"test",args,only=entry)
check("cc_launch_core","run",["--example","launch_core","--","baseline"],only="cc_launch_core")

# Each entry runs in isolation. The metric callback may be reached only
# after constructing the engine, so disable it independently of dispatch.
for example,entries in [
    ('cc_facts',['cc_grid']),
    ('cc_edges',['cc_list_part','cc_steps','cc_source','cc_source_part']),
    ('hello_core',['cc_metric','cc_example','cc_complete','cc_screen','cc_session']),
    ('notes_core',['cc_row_count','cc_env_key','cc_digits']),
]:
    for entry in entries:
        check(entry,"run",["--example",example],only=entry)
