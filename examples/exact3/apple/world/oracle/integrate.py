from native import prepare
from parity import finished,comparison
import re,os,subprocess,sys
REQUIRED={
    'chronobounce':{
        'apple_world_mounts_and_handles_fire_rewind_and_reset':'aw_rendered aw_record aw_notify aw_project aw_viewport'},
    'exact-apple-world':{
        'c_abi_short_record_buffer_preserves_unread_record_for_retry':'aw_inbox aw_loan aw_stash',
        'dual_clocks_are_monotonic_and_positive':'aw_launch aw_event aw_wall',
        'host::headless::tests::the_null_device_keeps_no_frame':'aw_null aw_enqueue aw_poll',
        'store::tests::a_save_is_replaced_whole_and_each_distinct_set_aside_is_kept':'aw_transaction aw_complete aw_chunk aw_compare aw_equal aw_suffix aw_stem_chunk',
        'store::tests::failed_set_aside_inhibits_overwriting_the_existing_save':'aw_failure_part',
        'ffi::tests::hid_usage_maps_letters_digits_arrows_and_rejects_unknown':'aw_hid',
        'ffi::tests::a_relaunch_reads_the_save_its_directory_holds':'aw_open aw_run aw_inbox',
        'hosted::tests::a_held_key_and_contact_do_not_survive_a_suspension':'aw_keys aw_stash',
        'hosted::tests::a_waiting_post_is_saved_and_replays_on_the_restored_first_tick':'aw_head aw_tail aw_metadata aw_piece aw_stash aw_post aw_ticks aw_anchors aw_history'}}
def missing(pkg,calls):
    return {test:sorted(set(required.split())-calls.get(test,set()))
            for test,required in REQUIRED[pkg].items() if set(required.split())-calls.get(test,set())}

def skipped(src):
    if sys.platform=='darwin': return []
    paths=[src/'apple/world/tests'/name for name in ('d33_and_m3_m4.rs','metal_hosted.rs','host_safety.rs')]
    return [name for path in paths for name in re.findall(r'#\[test\]\s+fn (\w+)',path.read_text())
        if path.stem!='host_safety' or name.startswith(('greybox_controller','swift_controller'))]

from pathlib import Path

def exercise(tree,work,run):
    from influence import challenge
    from consumers import compile_sites
    sites=compile_sites(tree,work,run)
    controls=challenge(tree,work,run)
    controls['consumers']=sites
    controls['ok']=controls['ok'] and sites['ok']
    dst=tree('integrated')
    prepare(dst,work)
    results={}
    src=Path(os.environ['RUST_TREE'])
    for name in ('apple/world/tests','game/fixtures/chronobounce'):
        for path in (src/name).rglob('*.rs'):
            assert path.read_bytes()==(dst/path.relative_to(src)).read_bytes()
    for name in ('hosted_tests','store','host','ffi'):
        path=Path('apple/world/src')/(name+'.rs')
        raw=(src/path).read_text()
        start=raw.rfind('\n#[cfg(test)]\nmod tests {')
        if name=='host': start=raw.rfind('\n    #[cfg(test)]\n    mod tests {')
        if name=='hosted_tests':start=0
        assert start>=0 and (dst/path).read_text().endswith(raw[start:]),name
    for pkg in ['chronobounce','exact-apple-world']:
        hits=work/(pkg+'.hits')
        hits.unlink(missing_ok=True)
        os.environ['AW_TRACE']=str(hits)
        try:
            log=run('cargo','test','--offline','--locked','-p',pkg,'--no-fail-fast','--','--test-threads=1',cwd=dst/'game')
            ok=True
        except subprocess.CalledProcessError as e:
            log=e.output+'\n'+e.stderr
            ok=False
        del os.environ['AW_TRACE']
        tests=re.findall(r'^test (\S+) \.\.\. ok$',log,re.M)
        failed=re.findall(r'^test (\S+) \.\.\. FAILED$',log,re.M)
        assert len(tests)==sum(map(int,re.findall(r'test result: \w+\. (\d+) passed',log)))
        if pkg=='chronobounce' and ok: assert 'apple_world_mounts_and_handles_fire_rewind_and_reset' in tests
        calls={}
        if hits.exists():
            for line in hits.read_text().splitlines():
                label,fn=line.rsplit('\t',1)
                if label in tests+failed: calls.setdefault(label,set()).add(fn)
        absent=missing(pkg,calls)
        if absent: print('missing K calls',absent,flush=True)
        print(pkg,len(tests),'passed',failed,flush=True)
        (work/(pkg+'.log')).write_text(log)
        results[pkg]=dict(finished=finished(log,ok,tests,failed),ok=ok and bool(tests) and not absent,missing=absent,passed=len(tests),tests=tests,failed=failed,
            named_threads=len(calls),no_direct_call=sorted(set(tests+failed)-calls.keys()),
            calls={key:sorted(calls[key]) for key in sorted(calls)},
            diagnostics=[line.replace(str(work),'$WORK') for line in log.splitlines() if 'panicked at' in line or line.startswith(('M3:', 'M4:', 'assertion', '  left:', ' right:', 'error:','error['))])
    apple=results['exact-apple-world']
    apple['adapter_results']=controls
    apple['ok']=apple['ok'] and controls['ok']
    return results

def baseline(work,run,pkg='exact-apple-world'):
    src=Path(os.environ['RUST_TREE'])
    try:
        log=run('cargo','test','--offline','--locked','-p',pkg,'--no-fail-fast','--','--test-threads=1',cwd=src/'game')
        ok=True
    except subprocess.CalledProcessError as e:
        log=e.output+'\n'+e.stderr
        ok=False
    (work/('stock.log' if pkg=='exact-apple-world' else 'stock-'+pkg+'.log')).write_text(log)
    passed=re.findall(r'^test (\S+) \.\.\. ok$',log,re.M)
    failed=re.findall(r'^test (\S+) \.\.\. FAILED$',log,re.M)
    print('stock',pkg,len(passed),'passed',failed,flush=True)
    return dict(finished=finished(log,ok,passed,failed),tests=passed,skipped=skipped(src) if pkg=='exact-apple-world' else [],ok=ok and bool(passed),passed=len(passed),failed=failed,
        diagnostics=[line.replace(str(src),'$RUST_TREE') for line in log.splitlines() if 'panicked at' in line or line.startswith(('M3:', 'M4:', 'assertion', '  left:', ' right:', 'error:','error['))])

def compare_runs(work,run,tree):
    stock=baseline(work,run)
    stock['dependent']=baseline(work,run,'chronobounce')
    data=exercise(tree,work,run)
    for pkg in ('chronobounce','exact-apple-world'):
        result=data[pkg]
        result['comparison']=comparison(stock if pkg=='exact-apple-world' else stock['dependent'],result)
        print(pkg,'comparison',result['comparison'],flush=True)
    return stock,data
