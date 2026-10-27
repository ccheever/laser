#!/usr/bin/env python3
"""Explicit checks for this lane's sources/report; staging belongs to the orchestrator.

@ref LLP 0002.003#36-benchmark-discipline — preserve protected inputs and validate the handoff.
"""
import ast
import hashlib
import json
from pathlib import Path
import re

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[5]
FILES = [HERE.parents[1]/'LAYOUT2.md', HERE.parent/'pmu/experiments.py',
         *[HERE/n for n in ['summarize.py', 'check_artifacts.py', 'source_checks.py']]]


def anchors(path):
    text = path.read_text()
    result = set(re.findall(r'<a id="([^"]+)"', text))
    for heading in re.findall(r'^#+ (.+)$', text, re.M):
        result.add(re.sub(r'[^a-z0-9 _-]', '', heading.lower()).replace(' ', '-'))
    return result


for path in FILES:
    text = path.read_text()
    assert text.endswith('\n') and all(line.rstrip() == line for line in text.splitlines()), path
    assert len(text.splitlines()) <= 1500, path
    if path.suffix == '.py':
        ast.parse(text, filename=str(path))
    for number, anchor in re.findall(r'@ref LLP ([0-9.]+)#([a-z0-9-]+)', text):
        targets = list((ROOT/'llp').glob(number+'-*.md'))
        assert len(targets) == 1 and anchor in anchors(targets[0]), (path, number, anchor)
    if path.suffix == '.md':
        for link in re.findall(r'\]\(([^)]+)\)', text):
            if '://' in link or link.startswith('#'):
                continue
            target, _, anchor = link.partition('#')
            destination = (path.parent/target).resolve()
            assert destination.exists(), (path, link)
            if anchor:
                assert anchor in anchors(destination), (path, link)

pins = json.loads((HERE/'original-pins.json').read_text())
for relative, sha in pins.items():
    path = ROOT/relative
    if path == HERE.parent/'pmu/experiments.py':
        path = HERE/'experiments-original.py'
    assert hashlib.sha256(path.read_bytes()).hexdigest() == sha, relative
print('PASS:',len(FILES),'source/report syntax, caps, whitespace, links and LLP references;',len(pins),'original input/source pins')
