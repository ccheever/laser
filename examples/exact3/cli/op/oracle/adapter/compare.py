"""Compare each test by binary and name. Reject missing results and crashes."""
from pathlib import Path
import json, re, sys

def read(path):
    tests = {}
    for block in re.split(r'^Running ', path.read_text(), flags=re.M)[1:]:
        header, body = block.split('\n', 1)
        suite = header.split()[1]
        result, = re.findall(r'^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;', body, re.M)
        entries = re.findall(r'^test (.+?) \.\.\. (ok|FAILED|ignored)$', body, re.M)
        assert [sum(state == s for _, state in entries) for s in ('ok', 'FAILED', 'ignored')] == list(map(int, result[1:])), header
        for test, state in entries:
            key = suite + '::' + test
            assert key not in tests
            tests[key] = state
    assert tests
    return tests

def compare(root):
    results = {side: read(root / (side + '.log')) for side in ('control', 'adapter')}
    failures = {side: sorted(k for k, status in tests.items() if status == 'FAILED')
                for side, tests in results.items()}
    for side, names in failures.items():
        print(side, 'failed tests', names)
    assert results['adapter'] == results['control'], 'adapter and control test outcomes differ'
    states = list(results['adapter'].values())
    return dict(passed=states.count('ok'), ignored=states.count('ignored'), failures=failures)

if __name__ == '__main__':
    root = Path(sys.argv[1])
    summary = compare(root)
    (root / 'comparison.json').write_text(json.dumps(summary, indent=2)+'\n')
