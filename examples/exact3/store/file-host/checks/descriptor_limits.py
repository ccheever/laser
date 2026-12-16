"""Check descriptor-limit subprocesses against the handles adapter."""
from collections import defaultdict
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

sys.path.insert(0,'oracle')
import verified

parent = 'a_store_of_500_run_files_fills_reads_and_reopens_under_a_limit_of_64'
child = 'store_of_500_run_files_under_a_limit_of_64'
report = Path('handles/limits.json')
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'file_host_groups/handles'
work = target/'fh'
stamp = work/'limits-check.json'
command = ['cargo','test','--offline','--locked','--release','-p','exact-store-file-host',
           '--features','observe','--test','descriptors','--','--include-ignored','--nocapture']
extern = ['--extern','fh_k='+str(work/'libfh_k.rlib'),'-Ldependency='+str(work)]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def identity():
    return [digest(Path('handles/evidence.json')),digest(Path(__file__)),digest(Path('checks/deferred_trace.rs')),digest(report)]


def harvest(text, capture):
    # The parent enforces the success/failure of all six modes, including
    # both exhaustion seeds. A no-op invocation of the child is insufficient.
    for name in (parent,child):
        assert re.search('^test '+name+r' \.\.\. ok$',text,re.M),name
    assert 'test result: ok. 2 passed; 0 failed; 0 ignored;' in text
    modes = re.findall(r'^(cap|limit|exhausted|none|create|create-none): ',text,re.M)
    assert modes == ['cap','limit','exhausted','none','create','create-none'],modes
    for prefix in ['seeded no eviction:', 'seeded no retry at a create:']:
        assert any(line.startswith(prefix) and 'Too many open files' in line for line in text.splitlines())
    by_process = defaultdict(set)
    owners = {}
    for p in capture.iterdir():
        mode,name,row = p.read_text().split('\n')
        if name==child:
            pid = int(p.name.split('-')[0])
            first = owners.setdefault(mode,pid)
            assert mode in modes and first==pid
            by_process[pid].add(row)
    assert len(by_process)==6,by_process.keys()
    assert set(owners)==set(modes)
    calls = {mode:sorted({r.split()[0] for r in by_process[owners[mode]]}) for mode in modes}
    assert all(any(n.startswith('fh_descriptor') for n in batch) for batch in calls.values())
    original = json.loads(Path('handles/evidence.json').read_text())
    checked = set(original['rung2']['answer_rejected']) & set(original['rung2']['omission_rejected'])
    assert all(set(batch)<=checked for batch in calls.values())
    rows = sorted(set.union(*by_process.values()))
    os.environ['CARGO_TARGET_DIR'] = str(target)
    os.environ.pop('FH_CAPTURE',None)
    sys.argv[1:] = ['handles']
    import group
    import run
    raw = group.setup()
    assert raw==(work/'host.lsrk').read_text() and run.evidence['sha256']==original['sha256']
    expected = group.compare_observed(rows,extern)
    run.replay(raw,group.check_code(expected),'descriptor_limits')
    data = dict(group_sha256=digest(Path('handles/evidence.json')),driver_sha256=digest(Path(__file__)),
                trace_sha256=digest(Path('checks/deferred_trace.rs')),
                tests=[parent,child],modes=modes,children=calls,observations=len(rows),
                arms=run.evidence['rung2']['arms'],tests_passed=run.evidence['rung2']['tests'],
                commands=[' '.join(command)]+run.evidence['rung3']['commands']+run.evidence['rung2']['commands'])
    report.write_text(json.dumps(data,indent=2)+'\n')
    stamp.write_text(json.dumps(identity())+'\n')
    print('Verified six descriptor-limit children and',len(rows),'distinct observations')


def check():
    # The compiler helper stages its files in the handles target.
    # The standalone validation stamp itself lives in the parent target.
    base = os.environ['CARGO_TARGET_DIR']
    os.environ['CARGO_TARGET_DIR'] = str(target)
    import run
    os.environ['CARGO_TARGET_DIR'] = base
    assert verified.valid('handles'), 'run handles/check.sh first'
    if (sys.argv[1:]==['verify'] or os.environ.get('FH_RESUME')=='1') and report.exists() and stamp.exists():
        if json.loads(stamp.read_text())==identity():
            print('Verified unchanged descriptor-limit integration')
            return
    if sys.argv[1:]:
        raise RuntimeError('missing or stale descriptor evidence, run handles/check.sh')
    stamp.unlink(missing_ok=True)
    with tempfile.TemporaryDirectory(dir=work) as folder:
        flags = ' '.join(extern)
        env = dict(os.environ,RUSTFLAGS=flags,RUSTDOCFLAGS=flags,FH_CAPTURE=folder,
                   CARGO_TARGET_DIR=str(work/'integrated-target'),RUST_TEST_THREADS='2')
        env.pop('EXACT_DESCRIPTOR_LIMIT',None)
        bridge = work/'integration/store/file-host/src/fh_calls.rs'
        original = bridge.read_text()
        assert original==(work/'fh_calls.rs').read_text()
        assert original.count('std::fs::write(')==original.count(',answer)).unwrap();')==7
        capture = original.replace('std::fs::write(', 'save(').replace(',answer)).unwrap();', ',answer));')
        try:
            bridge.write_text(capture+'\n'+Path('checks/deferred_trace.rs').read_text())
            result = subprocess.run(command,cwd=work/'integration',env=env,stdout=subprocess.PIPE,
                                    stderr=subprocess.STDOUT,text=True)
        finally:
            bridge.write_text(original)
        (work/'descriptor-limits.log').write_text(result.stdout)
        if result.returncode:
            raise RuntimeError(result.stdout[-3000:])
        harvest(result.stdout,Path(folder))


if __name__=='__main__':
    check()
