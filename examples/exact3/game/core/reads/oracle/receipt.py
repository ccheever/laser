"""Compare the fixture transcripts and count the unmodified integration tests."""
import hashlib
import json
from pathlib import Path
import re


def transcript(first, second):
    chunks = []
    for path in [first, second]:
        log = Path(path).read_text()
        assert 'test result: ok.' in log
        block = log[log.index('test ', log.index('running ')):log.index('test result:')]
        for line in block.splitlines():
            if line.startswith('test read::route_tests::trace::read_vectors '):
                continue
            if line.startswith('note: run with '):
                continue
            if line.startswith("thread '"):
                line = re.sub(r' \(\d+\) panicked at .*:', ' panicked:', line)
            if line:
                chunks.append(line.rstrip())
    text = '\n'.join(chunks) + '\n'
    # Match the entire checked-in transcript, including names and ignored cases.
    assert text.startswith('test ')
    return text


def results(name):
    text = Path(name+'.log').read_text()
    counts = re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;', text)
    assert counts and 'FAILED' not in text, name
    passed, ignored = map(sum, zip(*[(int(p), int(i)) for p,i in counts]))
    return dict(passed=passed, ignored=ignored)


def integration():
    actual = transcript('assigned-lib.log', 'assigned-suite.log')
    Path('assigned.txt').write_text(actual)
    assert actual == Path('stock.txt').read_text()
    core = results('core')
    drift = results('drift')
    assert core['passed'] and drift['passed']
    timings = results('timings')
    lib = results('assigned-lib')
    suite = results('assigned-suite')
    stock = results('stock-lib')
    assert stock['passed'] == lib['passed'] + 1 and stock['ignored'] == lib['ignored']
    assert suite == results('stock-suite')
    assert timings == dict(passed=lib['ignored'] + suite['ignored'], ignored=0)
    assert lib['passed'] + suite['passed'] + timings['passed'] == len(re.findall(r'^test ',actual,re.M))
    assert timings['passed'] == actual.count('ignored,')
    bypasses = json.loads(Path('bypass.json').read_text())
    return dict(core=core, drift=drift, adapter_release_wasm_check=True,
                binding_bypasses_rejected=len(bypasses), bypasses=bypasses,
                assigned=lib['passed'] + suite['passed'], ignored_cases_run_separately=timings['passed'],
                bun=Path('bun-version').read_text().strip(),
                cases_sha256=hashlib.sha256(actual.encode()).hexdigest(),
                commands=['bash oracle/adapter/check.sh',
                          'cargo check --offline --locked --release --target wasm32-unknown-unknown -p exact-game-core',
                          'cargo test --offline --locked -p exact-game-core',
                          'cargo test --offline --locked -p exact-game-drift',
                          'cargo test --offline --locked -p exact-game-core --lib -- --test-threads=1 --nocapture read::',
                          'cargo test --offline --locked -p exact-game-core --test suite -- --test-threads=1 --nocapture before:: marks:: present_reads::',
                          'cargo test --offline --locked --release -p exact-game-core --test suite -- --ignored --test-threads=1 --nocapture marks::measure present_reads::scope_timing_bars',
                          'python3 -B oracle/adapter/bypass.py',
                          'cargo test --offline --locked -p exact-game-core --lib --no-run --message-format=json'])
