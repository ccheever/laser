"""Reassemble an isolated kmutate copy with the exact committed Rust vectors."""
from pathlib import Path
import tempfile
import os
import subprocess
import json
import sys
import check
import linear
import join
import stack
import palette
import paint
import sides


class Suite:
    def __init__(self):
        self.parts = []

    def replay(self, name, source, tests, mutations):
        self.parts.append(tests)
        return {"commands": []}


def source(group):
    case = Suite()
    if group == 'channel':
        words = json.loads(Path('oracle/srgb/words.json').read_text())
        return linear.source_code() + linear.channel_cases(words)
    if group in ('inset', 'linear'):
        return join.inset + check.inset_cases(Path('oracle/inset.tsv').read_text().splitlines())
    if group in ('border', 'diagnostics', 'ancestry', 'decimal'):
        paint.replay(case, join.paint, Path('oracle/paint.jsonl').read_text())
        palette.replay(case, join.paint, Path('oracle/palette.jsonl').read_text())
        return join.paint + '\n'.join(case.parts)
    if group in ('catalogue', 'build_errors', 'sides'):
        sides.replay(case, join.sides, json.loads(Path('oracle/sides.json').read_text()))
        return join.sides + '\n'.join(case.parts)
    if group in ('packing', 'index', 'stacking', 'stacking_absent'):
        stack.replay(case, join.stack, Path('oracle/stack.jsonl').read_text())
        return join.stack + '\n'.join(case.parts)
    if group in ('lib', 'lifecycle', 'session', 'queue', 'launch', 'run', 'revision', 'product', 'measure', 'clock', 'turn', 'resources', 'pairs', 'image'):
        sys.path.insert(0, 'engine/oracle')
        import run
        return run.source + run.suite(Path('engine/oracle/cases.jsonl').read_text())
    raise ValueError(group)


def audit(names):
    import csv
    import hashlib
    def signature(row):
        return tuple(row[x] for x in ('file', 'line', 'was', 'became'))

    with open('mutation-survivors.tsv') as stream:
        documented = {signature(row) for row in csv.DictReader(stream, delimiter='\t') if row['reason']}
    observed = set()
    failures = []
    results = {}
    for name in names:
        with (Path(os.environ['TMPDIR']) / (name + '.tsv')).open() as stream:
            rows = list(csv.DictReader(stream, delimiter='\t', quoting=csv.QUOTE_NONE))
        assert rows or name == 'linear', name
        # Both engine and shared own a product.lsrk. Resolve by the
        # recorded relative path and require every row to agree.
        path = Path(rows[0]['file']) if rows else Path('paint/linear.lsrk')
        allowed = {Path(d, name + '.lsrk') for d in ('paint', 'engine', 'shared')}
        if name == 'channel':
            allowed.add(Path('oracle/srgb/channel.lsrk'))
        assert path in allowed, (path, name)
        lines = path.read_text().splitlines()
        for row in rows:
            assert row['file'] == str(path) and lines[int(row['line'])-1].strip() == row['source'], row
            if row['result'] == 'SURVIVED':
                observed.add(signature(row))
            elif row['result'] != 'refused':
                failures.append((signature(row), row['result'], row['seconds']))
        results[str(path)] = dict(sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
                                  seeded=len(rows), refused=sum(r['result']=='refused' for r in rows))
    expected = {item for item in documented if item[0] in results}
    print(json.dumps(results, indent=2), flush=True)
    if failures or expected != observed:
        raise SystemExit(f'Failed runs {failures}, unexplained {sorted(observed - expected)}, '
                         f'obsolete {sorted(expected - observed)}')


if __name__ == "__main__":
    if sys.argv[1] == '--audit':
        audit(sys.argv[2:])
        sys.exit(0)
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as tmp:
        file = Path(tmp) / 'trial.lsrk'
        file.write_text(source(sys.argv[1]))
        sys.exit(subprocess.run([os.environ['LASER'], 'test', file]).returncode)
