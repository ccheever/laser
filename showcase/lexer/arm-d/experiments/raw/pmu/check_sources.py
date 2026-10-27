#!/usr/bin/env python3
"""Check the untracked report and ignored collection sources explicitly.

@ref LLP 0002.003#36-benchmark-discipline — the tracked-file gate cannot see this lane's new files.
"""
import ast
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[5]
REPORT = HERE.parents[1] / 'PMU.md'
files = [REPORT] + sorted(HERE.glob('*.py')) + [HERE / 'collect.sh', HERE / 'inspect-options.m']


def anchors(path):
    text = path.read_text()
    result = set(re.findall(r'<a id="([^"]+)"', text))
    for heading in re.findall(r'^#+ (.+)$', text, re.M):
        result.add(re.sub(r'[^a-z0-9 _-]', '', heading.lower()).replace(' ', '-'))
    return result


for path in files:
    text = path.read_text()
    assert text.endswith('\n') and all(line.rstrip() == line for line in text.splitlines()), path
    assert len(text.splitlines()) <= 1500, path
    if path.suffix == '.py':
        ast.parse(text, filename=str(path))
    for number, anchor in re.findall(r'@ref LLP ([0-9.]+)#([a-z0-9-]+)', text):
        targets = list((ROOT / 'llp').glob(number + '-*.md'))
        assert len(targets) == 1 and anchor in anchors(targets[0]), (path, number, anchor)
    if path.suffix == '.md':
        for link in re.findall(r'\]\(([^)]+)\)', text):
            if '://' in link or link.startswith('#'):
                continue
            target, _, anchor = link.partition('#')
            destination = (path.parent / target).resolve()
            assert destination.exists(), (path, link)
            if anchor:
                assert anchor in anchors(destination), (path, link)

pins = json.loads((HERE / 'pins.json').read_text())
for relative, sha in pins['files'].items():
    assert hashlib.sha256((ROOT / relative).read_bytes()).hexdigest() == sha, relative
rows = json.loads((HERE / 'binaries.json').read_text())
with tempfile.TemporaryDirectory(prefix='laser-pmu-command-check-') as directory:
    temp = Path(directory)
    for row in rows:
        command = row['command']
        subprocess.run(['sh', '-n', '-c', command], check=True)
        output = command.rsplit(' --out ', 1)[1]
        existing = temp / (row['name'] + '.jsonl')
        existing.write_text('retained timing evidence\n')
        guarded = command.replace(output, str(existing))
        result = subprocess.run(['sh', '-c', guarded], capture_output=True, text=True)
        assert result.returncode != 0 and existing.read_text() == 'retained timing evidence\n', row
        assert not result.stdout and not result.stderr, row

print(f'{len(files)} source/report files pass caps, whitespace, syntax, links and @ref checks')
print(f'{len(pins["files"])} pinned hashes match; {len(rows)} row commands parse and refuse existing timing files')
