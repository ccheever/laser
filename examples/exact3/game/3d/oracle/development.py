"""Compare both unfiltered development runs, including ignored and failed names."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess

COMMAND = ['cargo', 'test', '--jobs', '1', '--offline', '--locked', '--no-fail-fast',
           '-p', 'exact-game-3d', '-p', 'exact-game-sky', '--', '--test-threads=2']


def identity(name, game):
    # Rustdoc includes the opening fence's line number, which moves when
    # an earlier method is replaced. Compare the complete example instead.
    match = re.fullmatch(r'(.+?\.rs) - (.+?) \(line (\d+)\)(.*)', name)
    if not match:
        return name
    path, item, line, mode = match.groups()
    lines = (game/path).read_bytes().splitlines(keepends=True)
    start = int(line) - 1
    assert lines[start].lstrip().startswith(b'/// ```'), name
    end = next(i for i in range(start + 1, len(lines)) if lines[i].strip() == b'/// ```')
    digest = hashlib.sha256(b''.join(lines[start:end+1])).hexdigest()
    return f'{path} - {item}{mode} [{digest}]'


def outcomes(log, status, game):
    rows = re.findall(r'(?m)^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; '
                      r'(\d+) ignored; (\d+) measured; (\d+) filtered out;', log)
    assert rows and status in (0, 101), log[-2000:]
    totals = [sum(map(int, column)) for column in zip(*rows)]
    cases = re.findall(r'(?m)^test (.+?) \.\.\. (ok|FAILED|ignored)(?:, .*?)?$', log)
    cases = sorted((identity(name, game), result) for name, result in cases)
    assert totals == [sum(v == value for _, v in cases) for value in ('ok', 'FAILED', 'ignored')] + [0, 0]
    assert totals[0] and bool(status) == bool(totals[1]), log[-2000:]
    failed = [name for name, result in cases if result == 'FAILED']
    diagnostic = ''
    if failed:
        assert failed == ['every_test_file_is_registered'], failed
        diagnostic = next(line for line in log.splitlines() if line.startswith('error: Bun '))
        assert 'is older than the pinned Bun' in diagnostic, diagnostic
    return cases, dict(exit=status, programs=len(rows), passed=totals[0], failed=failed,
                       ignored=totals[2], filtered=totals[4], diagnostic=diagnostic)


def compare(run, work, tree, info):
    from adapter.overlay import prepare
    game, _ = prepare(run, work, tree)

    def suite(label, cwd, **extra):
        print('Development suite', label, flush=True)
        p = subprocess.run(COMMAND, cwd=cwd, env={**os.environ, **extra},
                           stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        raw = p.stdout + p.stderr
        (work / (label + '.log')).write_bytes(raw)
        return outcomes(raw.decode(), p.returncode, cwd)

    stock, reference = suite('stock', tree/'game')
    trace = work/'calls.tsv'
    adapted, result = suite('adapter', game, G3_PRODUCER_ENTRIES=str(trace),
                            G3_FIT_TRACE=str(work/'frames.bin'))
    assert stock == adapted, (set(stock) - set(adapted), set(adapted) - set(stock))
    assert reference == result, (reference, result)
    callers = {row.split('\t')[0] for row in trace.read_text().splitlines()}
    assert callers
    receipt = dict(compiler=info['compiler'], exact3=info['exact3'], host=os.uname().machine,
                   archive_sha256=hashlib.sha256((work/'libg3.a').read_bytes()).hexdigest(),
                   command=COMMAND, **result, producer_cases=len(callers),
                   stock_exit=reference['exit'], matching_outcomes=len(stock),
                   outcomes_sha256=hashlib.sha256(json.dumps(stock).encode()).hexdigest())
    Path('oracle/development.json').write_text(json.dumps(receipt, indent=2) + '\n')
    print(receipt)
