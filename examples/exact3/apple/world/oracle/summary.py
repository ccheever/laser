"""Join the host repeats to this run's evidence, including failed checks."""
from artifacts import report as artifact
from pathlib import Path
from collections import Counter
import os,sys,re,hashlib,json
from join import join

def summarize():
    base=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'aw'
    output=artifact('evidence.json')
    def current(path):
        assert path.stat().st_mtime_ns>=(base/'suite.lsrk').stat().st_mtime_ns, f'stale {path}'
        data=json.loads(path.read_text())
        if 'source_sha256' in data:
            assert data['source_sha256']==hashlib.sha256(join().encode()).hexdigest()
            assert data['compiler_pin']==os.environ['K_PIN'] and data['rust_pin']==os.environ['EXACT3_PIN']
        return data
    evidence=current(output)
    if sys.platform!='darwin':
        root=Path(os.environ['RUST_TREE'])/'apple/world'
        skipped=set(evidence['stock']['skipped'])
        for f in [root/'tests/world_host.rs',root/'src/host.rs',root/'src/ffi.rs']:
            skipped.update(re.findall(r'#\[cfg\([^\n]*target_vendor = "apple"[^\n]*\]\s*#\[test\]\s*fn (\w+)',f.read_text()))
        evidence['stock']['skipped']=sorted(skipped)
    cases=evidence['integration']['exact-apple-world']
    from parity import comparison,repeat_match
    evidence['failure_comparison']=comparison(evidence['stock'],cases)
    assert evidence['failure_comparison']==cases['comparison']
    evidence['ok']=evidence['ok'] and evidence['failure_comparison']['ok']
    evidence['strict_pass']=all(row['ok'] for row in evidence['integration'].values()) and evidence['stock']['ok'] and evidence['stock']['dependent']['ok']
    external={'d33_release_tick_p95_stays_within_d9_planar_and_spatial_bars',
        'seeded_uniform_clear_stub_is_refused','swift_controller_snapshots_follow_mount_and_view_lifetimes',
        'host::headless::tests::the_headless_wait_reads_the_clock_the_host_reports',
        'host::headless::tests::seeded_a_pacer_on_its_own_clock_is_refused'}
    lost=sorted(set(cases['no_direct_call'])-external)
    cases['unexpected_untraced']=lost
    if lost: print('missing direct test thread observations',lost)
    evidence['ok']=evidence['ok'] and not lost
    extra=current(artifact('contacts.json'))
    evidence['conditional']={k:extra[k] for k in ('commands','rustflags','passed','failed','ok','skipped')}
    evidence['ok']=evidence['ok'] and extra['ok']
    for label in ['resume','anchors']:
        report=current(artifact(label+'.json'))
        if 'skipped' in report:
            evidence[label]=report
            continue
        results=report['results']
        passes=Counter(r['arm'] for r in results if r['ok'])
        totals=Counter(r['arm'] for r in results)
        evidence[label]=dict(test=report['test'],flags=report['flags'],runs=totals,
                             passed={arm:passes[arm] for arm in totals})
        if label=='anchors':
            ok=totals==Counter(stock=20,integrated=20,traced=20) and totals==passes
        else:
            ok=repeat_match(results)
        evidence[label]['ok']=ok
        evidence['ok']=evidence['ok'] and ok
        evidence['strict_pass']=evidence['strict_pass'] and totals==passes
    evidence['strict_pass']=evidence['strict_pass'] and evidence['ok']
    output.write_text(json.dumps(evidence,indent=2)+'\n')
    print('combined check', 'passed' if evidence['ok'] else 'failed')
    return evidence['ok']

if __name__=='__main__': raise SystemExit(int(not summarize()))
