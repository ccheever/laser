"""Reassemble an isolated kmutate copy with the exact committed Rust vectors."""
from pathlib import Path
import tempfile
import os
import subprocess
import json
import sys
import check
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
    if group in ('inset', 'linear'):
        return join.inset + check.inset_cases(Path('oracle/inset.tsv').read_text().splitlines())
    if group == 'border':
        paint.replay(case, join.paint, Path('oracle/paint.jsonl').read_text())
        palette.replay(case, join.paint, Path('oracle/palette.jsonl').read_text())
        return join.paint + '\n'.join(case.parts)
    if group == 'sides':
        sides.replay(case, join.sides, json.loads(Path('oracle/sides.json').read_text()))
        return join.sides + '\n'.join(case.parts)
    if group in ('packing', 'stacking', 'stacking_absent'):
        stack.replay(case, join.stack, Path('oracle/stack.jsonl').read_text())
        return join.stack + '\n'.join(case.parts)
    if group in ('lib', 'lifecycle', 'queue', 'launch', 'run'):
        sys.path.insert(0, 'engine/oracle')
        import run
        return run.source + run.suite(Path('engine/oracle/cases.jsonl').read_text())
    raise ValueError(group)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as tmp:
        file = Path(tmp) / 'trial.lsrk'
        file.write_text(source(sys.argv[1]))
        sys.exit(subprocess.run([os.environ['LASER'], 'test', file]).returncode)
