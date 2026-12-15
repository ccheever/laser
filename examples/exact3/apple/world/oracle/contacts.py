"""Run the extra Rust cases hidden by the two-contact and snapshot cfg at the pin."""
import sys, os, json, re, subprocess, hashlib
from artifacts import report as artifact
from pathlib import Path
from native import prepare
from join import join

def check_contacts():
    import check as c
    work=c.work
    src=Path(os.environ['RUST_TREE'])
    source=join()
    (work/'world.lsrk').write_text(source)
    c.run(c.laser,'build','world.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libworld.a')
    dst=c.tree('two')
    prepare(dst,work)
    for name in ('src/hosted_tests.rs','tests/world_host.rs','tests/host_safety.rs'):
        path=Path('apple/world')/name
        assert (dst/path).read_bytes()==(src/path).read_bytes()
    ffi=(src/'apple/world/src/ffi.rs').read_text()
    tests=ffi[ffi.rindex('\n#[cfg(test)]\nmod tests {'):]
    assert (dst/'apple/world/src/ffi.rs').read_text().endswith(tests)
    trace=work/'contacts.hits'
    trace.unlink(missing_ok=True)
    os.environ['AW_TRACE']=str(trace)
    os.environ['RUSTFLAGS']=(os.getenv('RUSTFLAGS','')+' --cfg exact_game_two_contacts').strip()
    if sys.platform=='darwin': os.environ['RUSTFLAGS']+=' --cfg exact_world_snapshot'
    cmd=['cargo','test','--offline','--locked','-p','exact-apple-world','--lib',
         '--test','world_host','--test','host_safety','--no-fail-fast','--','--test-threads=1']
    try:
        log=c.run(*cmd,cwd=dst/'game')
        ok=True
    except subprocess.CalledProcessError as e:
        ok=False
        log=e.output+'\n'+e.stderr
    passed=re.findall(r'^test (\S+) \.\.\. ok$',log,re.M)
    failed=re.findall(r'^test (\S+) \.\.\. FAILED$',log,re.M)
    relevant=['hosted::tests::losing_focus_cancels_each_queued_contact_at_its_last_position',
        'both_contacts_can_begin_again_when_the_world_returns_to_its_window',
        'greybox_controller_disconnect_releases_only_its_controls_through_the_c_abi']
    snapshot='ffi::tests::offscreen_snapshot_captures_bgra8_frame_and_reads_on_main'
    skipped=[]
    if sys.platform=='darwin': relevant.append(snapshot)
    else: skipped=[relevant.pop(),snapshot]
    calls={name:set() for name in relevant}
    if trace.exists():
        for line in trace.read_text().splitlines():
            name,fn=line.rsplit('\t',1)
            if name in calls: calls[name].add(fn)
    ok=ok and all(x in passed and calls[x] for x in relevant)
    if snapshot in calls: ok=bool(ok and 'aw_snapshot' in calls[snapshot])
    data=dict(skipped=skipped,compiler_pin=os.environ['K_PIN'],rust_pin=os.environ['EXACT3_PIN'],
        source_sha256=hashlib.sha256(source.encode()).hexdigest(),rustc=c.run('rustc','--version').strip(),
        rustflags=os.environ['RUSTFLAGS'],commands=c.commands,ok=ok,passed=len(passed),failed=failed,
        calls={name:sorted(fns) for name,fns in calls.items()},
        diagnostics=[line.replace(str(work),'$WORK') for line in log.splitlines()
                     if 'panicked at' in line or line.startswith(('error:','error[','assertion','  left:', ' right:', 'offscreen Metal'))])
    artifact('contacts.json').write_text(json.dumps(data,indent=2)+'\n')
    print('two-contact and snapshot cfg',len(passed),'passed',failed,flush=True)
    return ok

if __name__=='__main__':
    # The scratch overlay, trace and generated bindings must remain paired.
    import fcntl
    target=Path(os.environ['CARGO_TARGET_DIR'])
    target.mkdir(parents=True,exist_ok=True)
    with (target/'contacts.lock').open('a') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX)
        raise SystemExit(int(not check_contacts()))
