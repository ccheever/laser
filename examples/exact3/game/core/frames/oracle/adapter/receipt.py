"""The Rust host uses only the exported scalar and slice portions of frames."""
import hashlib
import json
from pathlib import Path
import re


def adapter_digest():
    h=hashlib.sha256()
    for path in sorted(Path(__file__).resolve().parent.iterdir()):
        if path.suffix in ('.rs','.sh','.py'):
            h.update(path.name.encode()+b'\0'+hashlib.sha256(path.read_bytes()).digest())
    import runpy
    source=runpy.run_path(str(Path(__file__).with_name('notices.py')))['source']
    h.update(source().encode())
    h.update(runpy.run_path(str(Path(__file__).with_name('run_owner.py')))['source']().encode())
    dirs=runpy.run_path(str(Path(__file__).with_name('directories.py')))
    for name in dirs['methods']: h.update(dirs['source'](name).encode())
    return h.hexdigest()


def bridge():
    home = Path(__file__).resolve().parents[2]
    # The first sections are the scalar ABI. Exclude the private record
    # callers of Looks from the adapter. Keep them in the standalone replay.
    sections = {
        'targets.lsrk': '// Append one new',
        'driver.lsrk': '// A session lends',
        'scopes.lsrk': 'fn gc_frames_group',
        'present.lsrk': 'record GcGlobalOut',
        'publish.lsrk': '// Pool layout',
        'shared.lsrk': None,
        'cleanup.lsrk': None,
    }
    joined=(home/'join').read_text().splitlines()
    assert [p for p in joined if p not in ['warm.lsrk','keys.lsrk']]==list(sections)
    readers=(home/'readers.lsrk').read_text()
    report=readers[readers.index('// Export a presentation'):].split('// Mark scan')[0]
    import runpy
    core=home.parent
    reads=runpy.run_path(str(core/'oracle/base/recording_provider.py'))['source'](core)
    reads=reads.replace('pub fn gc_read_contains(', '@export_abi\npub fn gc_read_contains(')
    recording=runpy.run_path(str(core/'oracle/shared.py'))['internal'](core/'shared/recording.lsrk')
    account=(home/'attempt.lsrk').read_text()
    account=account[account.index('// Counts are changed'):]
    parts=[readers.splitlines()[0],(home/'pair.lsrk').read_text(),report,reads,recording,account]
    for path, end in sections.items():
        src=(home/path).read_text()
        if path=='present.lsrk': src=src[src.index('@export_abi\npub fn gc_frames_full'):]
        if end:
            assert src.count(end)==1
            src=src[:src.index(end)].rstrip()+'\n'
        parts.append(src)
    internal=runpy.run_path(str(core/'oracle/shared.py'))['internal']
    parts.extend(internal(core/'shared'/(part+'.lsrk')) for part in ('pieces','wake'))
    parts.append((home/'run_loans.lsrk').read_text())
    return '\n'.join(parts)


def counts(log):
    text=log.read_text()
    results=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;', text)
    assert results and 'FAILED' not in text, log
    return dict(passed=sum(int(p) for p,_ in results),ignored=sum(int(i) for _,i in results))


def integration(folder):
    assert (folder/'frames.lsrk').read_text()==bridge()
    core=counts(folder/'core.log')
    drift=counts(folder/'drift.log')
    timings=counts(folder/'measurements.log')
    assert core['passed'] and drift['passed'] and timings['passed'] and not timings['ignored']
    skipped=json.loads((folder/'skips.json').read_text())
    seen=sorted(f.name for f in (folder/'calls').iterdir() if f.read_bytes()==b'called')
    notices=['notice_create','notice_new','notice_update']
    runs=['run_'+n for n in ('new','create','prepare','declare','retire')]
    from .directories import methods
    dirs=[group+'_'+n for group,ops in methods.items() for n in ['new','create']+ops]
    for name in notices+runs+dirs: seen.remove(name)
    assert seen==sorted(skipped), (set(skipped)-set(seen),set(seen)-set(skipped))
    # Match the original test names and exclude nested modules assigned to Looks.
    text=(folder/'core.log').read_text()
    root=folder/'integrated/game/core'
    rows={}
    shared='src/present/shared.rs'
    fixture=(root/shared).read_text().split('mod tests {',1)[1]
    names=re.findall(r'#\[test\]\s*fn (\w+)\(',fixture)
    assert names
    for name in names:
        assert re.search(r'^test present::shared::tests::'+name+r' \.\.\. ok$',text,re.M)
    assert 'gc_frames_fold_step' in seen
    for path in (Path(__file__).resolve().parents[2]/'coverage.csv').read_text().splitlines()[1:]:
        rel=path.split(',')[0].removeprefix('game/core/')
        if not rel.startswith(('src/tests/','tests/')):
            continue
        tests=re.findall(r'#\[test\]\s*(?:#\[[^\n]+\]\s*)*fn (\w+)\(', (root/rel).read_text())
        assert tests
        matched=[]
        for name in tests:
            found=re.findall(r'^test (?:[\w:]+::)?'+name+r' \.\.\. (ok|ignored)',text,re.M)
            assert len(found)==1,(name,found)
            matched.extend(found)
        rows[rel]=dict(passed=matched.count('ok'),ignored=matched.count('ignored'))
    assert timings['passed']==sum(item['ignored'] for item in rows.values())
    return dict(files=['game/core/'+shared], shared_tests=names,
                directory_methods=dirs, directory_substitutions=8, run_methods=runs, run_substitutions=3, notification_methods=notices, substituted_slot_refused=True, runtime_entries=seen, bypasses_refused=len(skipped), scope='partial runtime forwarding, not full replacement',
                source_sha256=hashlib.sha256(bridge().encode()).hexdigest(),
                core=core,drift=drift,assigned=rows,release_ignored_run=timings,
                commands=['laser build frames.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libframes.a',
                          'bash oracle/adapter/check.sh',
                          'python3 -B oracle/adapter/notices.py audit',
                          'python3 -B oracle/adapter/audit.py',
                          'python3 -B oracle/adapter/directories.py audit',
                          'python3 -B oracle/adapter/run_owner.py audit',
                          'rustc --edition=2021 -Lnative=. -lstatic=frames oracle/adapter/probes.rs',
                          './probes and one SKIP_ENTRY run for each generated frame binding',
                          'cargo test --offline --locked -p exact-game-core',
                          'cargo test --offline --locked -p exact-game-drift',
                          'python3 -B oracle/adapter/timings.py',
                          'cargo build --offline --locked --release -p exact-game-core --message-format=json',
                          'rustc --test --edition=2021 -O -Coverflow-checks=yes -Adead_code [Cargo and K paths] measurements.rs',
                          './measurements --ignored --test-threads=1 --nocapture'])
