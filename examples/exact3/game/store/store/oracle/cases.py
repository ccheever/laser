"""Use libtest itself to supply the fixture values, closures and unwinds."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess

FILES = ('fallback_contract','lifecycle','poison','sound','store')


def stock(rust, target, log):
    command = ['cargo','test','--locked','--offline','-p','exact-game-store','-p','exact-game-core']
    with log.open('w') as stream:
        subprocess.run(command, cwd=rust/'game', env=dict(os.environ, CARGO_TARGET_DIR=str(target)),
                       stdout=stream, stderr=subprocess.STDOUT, check=True)


def paths(log, cwd):
    programs = {}
    for line in log.read_text().splitlines():
        match = re.search(r'Running tests/(\w+)\.rs \((.*)\)$', line)
        if match and match[1] in FILES and 'exact-game-core' not in match[2]:
            programs[match[1]] = (cwd/match[2]).resolve(strict=True)
    assert set(programs)==set(FILES), programs
    return programs


def totals(log):
    result = {}
    package = None
    for line in log.read_text().splitlines():
        if line.startswith('    Finished') and result:
            break
        if line.strip().startswith(('Running ', 'Doc-tests ')):
            key = re.search('exact[-_]game[-_](store|core)', line)
            if key:
                package = key[1]
        counts = re.match(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;', line)
        if counts:
            record = result.setdefault(package, dict(passed=0, failed=0, ignored=0))
            for name, n in zip(record, counts.groups()):
                record[name] += int(n)
    assert set(result)=={'store','core'}, result
    return result


def cases(exe, cwd):
    listed = subprocess.check_output([exe,'--list','--format','terse'], cwd=cwd, text=True)
    return [line.split(': ')[0] for line in listed.splitlines() if line.endswith(': test')]


def observe(exe, cwd, name, selector=''):
    env = dict(os.environ, STORE_TEST_PROBE=selector, RUST_BACKTRACE='0')
    # Every native case, including the ignored sparse timing workload.
    cmd = [exe,'--exact',name,'--include-ignored','--nocapture','--test-threads=1']
    proc = subprocess.run(cmd, cwd=cwd, env=env, stdout=subprocess.PIPE,
                          stderr=subprocess.STDOUT, text=True)
    output = proc.stdout
    assert proc.returncode == 0 and 'test result: ok. 1 passed;' in output, (name,output[-800:])
    # Compare the public reason of every panic, including repeated calls
    # that were caught. Internal source lines in the two builds may differ.
    reasons = re.findall(r'panicked at [^\n]*:\n([^\n]+)', output)
    entries = sorted(set(re.findall(r'K_REACHED ([\w.]+)', output)))
    return reasons, entries


def compare(here, rust, stocklog, work):
    other = work/'store-overlay/game/store'
    original = rust/'game/store'
    log = work/'store-joined-check/integrated.log'
    left, right = paths(stocklog,original.parent), paths(log,other.parent)
    baseline = totals(stocklog)
    assert baseline == totals(log), (baseline, totals(log))
    calls = {f'store.{name}' for p in here.glob('*.lsrk') if not re.search(r'^owner ',p.read_text(),re.M)
             for name in re.findall(r'^pub fn (gs_\w+)\(',p.read_text(),re.M)}
    linked={n for p in (other/'src').rglob('*.rs') for n in re.findall(r'\b(gs_\w+)\s*\(',p.read_text())}
    calls &= {'store.'+n for n in linked}
    calls.update('schema.' +n for n in re.findall(r'^\s*fn (gs_schema_\w+)\(',
                 (here/'schema_owner.lsrk').read_text(),re.M))
    calls.update('history.'+n for n in re.findall(r'^\s*fn (gs_history_\w+)\(',
                 (here/'history_owner.lsrk').read_text(),re.M))
    result = dict(stock=baseline, commands=[
        'cargo test --locked --offline -p exact-game-store -p exact-game-core',
        'TEST --list --format terse',
        'TEST --exact CASE --include-ignored --nocapture --test-threads=1',
        'STORE_TEST_PROBE=trace TEST --exact CASE --include-ignored --nocapture --test-threads=1'],
        files={})
    for file in FILES:
        rel = Path('tests')/(file+'.rs')
        assert (original/rel).read_bytes()==(other/rel).read_bytes()
        names = cases(left[file],original)
        assert names and names==cases(right[file],other)
        inputs = set(re.findall(r'#\[test\](?:\s*#\[[^\]]+\])*\s*fn (\w+)\(', (original/rel).read_text()))
        excluded = sorted(inputs-set(names))
        assert excluded == (['seeded_current_copy_aliases_a_live_writer'] if file=='sound' else []), excluded
        report = dict(sha256=hashlib.sha256((original/rel).read_bytes()).hexdigest(),
                      excluded=excluded, cases={})
        for name in names:
            answers, _ = observe(left[file],original,name)
            actual, hits = observe(right[file],other,name,'trace')
            assert answers == actual, (name, answers[:4],actual[:4])
            reached = sorted(set(hits) & calls)
            assert reached, (file,name,hits)
            report['cases'][name] = dict(entries=reached, panic_messages=answers)
        result['files'][file]=report
        print(file,len(names),'native case pairs',flush=True)
    seen = {fn for detail in result['files'].values() for row in detail['cases'].values()
            for fn in row['entries']}
    assert calls == seen, calls-seen
    (here/'cases.json').write_text(json.dumps(result,indent=2)+'\n')
    return {name: dict(pairs=len(info['cases']), excluded=info['excluded'],
                       panics=sum(len(n['panic_messages']) for n in info['cases'].values()))
            for name, info in result['files'].items()}
