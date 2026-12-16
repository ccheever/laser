import controls,reservations
import os, shutil, re, subprocess, sys
from pathlib import Path

def indexed(tree,dest):
    if dest.exists(): shutil.rmtree(dest)
    shutil.copytree(tree,dest,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    for args in (['init','-q'],['add','--force','--all']):
        subprocess.run(['git']+args,cwd=dest,check=True)

def test(tree,work,mode):
    dest=work/mode
    if mode=='stock':
        indexed(tree,dest)
        # A copied source can predate an instrumented Cargo artifact.
        (dest/'loop/src/hourly/apple_trace.rs').touch()
    env=dict(os.environ,CARGO_TARGET_DIR=str(work/(mode+"-target")))
    developer=Path(Path.home().anchor)/'Applications'/'Xcode.app'/'Contents'/'Developer'
    if (developer/'usr/bin/simctl').exists():
        env.setdefault('DEVELOPER_DIR',str(developer))
    witness=work/'witness'
    if mode=='adapter':
        if witness.exists():shutil.rmtree(witness)
        witness.mkdir()
        env['TRACE_WITNESS']=str(witness)
        reservations.start(work,env)
    for path in ['src/checks/tests/apple_trace.rs','src/hourly/apple_trace_tests.rs','tests/apple_trace_refresh.rs']:
        assert (dest/'loop'/path).read_bytes()==(tree/'loop'/path).read_bytes()
    cmd=['cargo','test','--offline','--locked','-p','exact-loop','--no-fail-fast','--lib','--test','apple_trace_refresh','--','apple_trace','recorded_apple_writers','apple_simulator_calls','a_daily_run_advertises_the_trace_of_the_hourly_publisher_it_pulls','--test-threads=1']
    proc=subprocess.run(cmd,cwd=dest,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    log=proc.stdout
    (work/(mode+'.log')).write_text(log)
    print(log[-2700:])
    ok=re.findall(r'^test (\S+) \.\.\. (?:hourly:.*\n)?ok$',log,re.M)
    failed=re.findall(r'^test (\S+) \.\.\. FAILED$',log,re.M)
    assert ok and proc.returncode==0 and not failed, (mode,failed)
    assert len(ok)==sum(int(n) for n in re.findall(r'test result: \w+\. (\d+) passed',log)),(ok,log[-1500:])
    if mode=='adapter':
        names=sorted(f.name for f in witness.iterdir())
        assert {'lo_trace_parse','lo_trace_audit_read','lo_trace_refusals','lo_trace_message','lo_trace_recording','lo_trace_recorded_for','lo_trace_identities','lo_trace_members','lo_trace_request','lo_trace_coverage','lo_trace_step'}<=set(names),names
        if sys.platform=='darwin':
            entries=sorted(controls.actual(work))
            assert names==entries,(names,entries)
    reservation=reservations.verify(work,env,log) if mode=='adapter' else None
    skipped=[] if sys.platform=='darwin' else [
        'hourly::apple_trace_tests::real_simctl_guard_refuses_unreserved_creation_and_boot',
        'apple_trace_refresh_records_only_successful_requested_rows',
    ]
    for test in ['src/checks/tests/apple_trace.rs','src/hourly/apple_trace_tests.rs','tests/apple_trace_refresh.rs']:
        source=(tree/'loop'/test).read_text()
        for name in re.findall(r'#\[test\]\s*(?:#\[cfg[^\n]*\]\s*)?fn (\w+)',source):
            assert any(case.split('::')[-1]==name for case in ok+skipped),name
    return dict(command=' '.join(cmd),reservation=reservation,passed=ok,platform_exclusions=skipped,failed=failed,exit=proc.returncode,entries=names if mode=='adapter' else [])

def install(tree,work,copy=True):
    dest=work/'adapter'
    if copy: indexed(tree,dest)
    crate=dest/'loop'
    src=crate/'src/hourly'
    target=src/'apple_trace.rs'
    target.write_text('\n'.join(Path('oracle/adapter',f+'.rs').read_text() for f in ['trace','host']))
    controls.instrument(work,src/'trace_bindings.rs')
    shutil.copy('oracle/fixture.rs',src/'trace_fixture.rs')
    build=crate/'build.rs'
    build.write_text((tree/'loop/build.rs').read_text().replace('fn main() {',f'''fn main() {{
    println!("cargo:rustc-link-search=native={work}");
    println!("cargo:rustc-link-lib=static=trace");
    println!("cargo:rustc-link-lib=static=store");
    println!("cargo:rerun-if-changed={work}/libstore.a");
    println!("cargo:rerun-if-changed={work}/libtrace.a");'''))

def capture(tree,work):
    import json
    dest=work/'stock'
    module=dest/'loop/src/hourly/apple_trace.rs'
    original=(tree/'loop/src/hourly/apple_trace.rs').read_text()
    module.write_text(original.replace('pub(crate) fn refusals(', 'pub(crate) fn stock_refusals(')+'\n'+Path('oracle/audit.rs').read_text())
    audit=work/'audit.jsonl'
    audit.write_text('')
    env=dict(os.environ,CARGO_TARGET_DIR=str(work/'capture-target'),TRACE_AUDIT=str(audit),TRACE_CAPTURE=str(work/'capture.json'))
    cmd=['cargo','test','--offline','--locked','-p','exact-loop','--lib','--','checks::tests::apple_trace::','observe_trace_capture','--test-threads=1']
    try:
        proc=subprocess.run(cmd,cwd=dest,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        if proc.returncode: print(proc.stdout[-2500:])
        proc.check_returncode()
    finally:
        module.write_text(original)
    return {'command':' '.join(cmd),'audits':len(audit.read_text().splitlines()),'captures':len(json.loads((work/'capture.json').read_text()))}
