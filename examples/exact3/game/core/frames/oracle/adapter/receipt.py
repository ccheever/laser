"""The Rust host uses only the exported scalar and slice portions of frames."""
import hashlib
from pathlib import Path
import re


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
    }
    assert list(sections)+['keys.lsrk']==(home/'join').read_text().splitlines()
    parts=[(home.parent/'reads/recorder.lsrk').read_text()]
    for path, end in sections.items():
        src=(home/path).read_text()
        if end:
            assert src.count(end)==1
            src=src[:src.index(end)].rstrip()+'\n'
        parts.append(src)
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
    assert core['passed'] and drift['passed'] and timings==dict(passed=3,ignored=0)
    # Match the original test names and exclude nested modules assigned to Looks.
    text=(folder/'core.log').read_text()
    root=folder/'integrated/game/core'
    rows={}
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
    return dict(scope='partial runtime forwarding, not full replacement',
                source_sha256=hashlib.sha256(bridge().encode()).hexdigest(),
                core=core,drift=drift,assigned=rows,release_ignored_run=timings,
                commands=['laser build frames.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libframes.a',
                          'bash oracle/adapter/check.sh',
                          'cargo test --offline --locked -p exact-game-core',
                          'cargo test --offline --locked -p exact-game-drift',
                          'python3 -B oracle/adapter/timings.py',
                          'cargo build --offline --locked --release -p exact-game-core --message-format=json',
                          'rustc --test --edition=2021 -O -Coverflow-checks=yes -Adead_code [Cargo and K paths] measurements.rs',
                          './measurements --ignored --test-threads=1 --nocapture'])
