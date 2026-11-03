#!/usr/bin/env python3
"""[observed] Source preservation, generation, statement spans and artifact checks."""
import ast
import hashlib
import json
import re
import subprocess
from pathlib import Path

PACKAGE = Path(__file__).resolve().parent
ROOT = PACKAGE.parent
RAW = ROOT/'raw/ck1l'


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    sources = json.loads((RAW/'protected-sources.json').read_text())
    changed = [n for n,h in sources.items() if not (ROOT/n).exists() or digest(ROOT/n) != h]
    oleans = json.loads((RAW/'protected-oleans.json').read_text())
    changed_oleans = []
    for n, expected in oleans.items():
        p = ROOT/n
        if not p.exists() or [p.stat().st_size,p.stat().st_mtime_ns] != expected:
            changed_oleans.append(n)
    before = {str(p.relative_to(PACKAGE)):digest(p) for p in (PACKAGE/'CheckCostLayout').glob('*.lean')}
    subprocess.run(['python3',str(PACKAGE/'generate.py')],cwd=PACKAGE,check=True)
    after = {str(p.relative_to(PACKAGE)):digest(p) for p in (PACKAGE/'CheckCostLayout').glob('*.lean')}
    assert before == after, 'generator changes delivered sources'
    spans = 0
    for p in (ROOT/'validator-layout/Layout/Dscan/SliceG').glob('Blocks*.lean'):
        old = dict(re.findall(r'theorem (\w+)\b(.*?)(?= :=)',p.read_text(),re.S))
        new = dict(re.findall(r'theorem (\w+)\b(.*?)(?= :=)',(PACKAGE/'CheckCostLayout'/p.name).read_text(),re.S))
        for n,s in old.items():
            assert new[n] == s, (p,n)
            spans += 1
    original = ROOT/'validator-layout/Layout/Dscan/SliceG/PartitionChecks.lean'
    old = dict(re.findall(r'theorem (\w+)\b(.*?)(?= :=)',original.read_text(),re.S))
    new = dict(re.findall(r'theorem (\w+)\b(.*?)(?= :=)',(PACKAGE/'CheckCostLayout/Partitions.lean').read_text(),re.S))
    assert old == new
    spans += len(old)
    files = [p for p in PACKAGE.rglob('*') if p.is_file() and '.lake' not in p.parts and '__pycache__' not in p.parts]
    largest = max((len(p.read_text().splitlines()),str(p.relative_to(PACKAGE))) for p in files)
    forbidden = []
    for p in files:
        text = p.read_text()
        if p.suffix == '.lean' and re.search(r'\b(sorry|native_decide|bv_decide)\b|Lean\.ofReduceBool|@\[implemented_by',text):
            forbidden.append(str(p.relative_to(PACKAGE)))
        if p.suffix == '.py':
            ast.parse(text,filename=str(p))
    hashes = {str(p.relative_to(ROOT)):digest(p) for p in files}
    hashes['showcase/checking/ReplayProfile.lean'] = digest(ROOT/'showcase/checking/ReplayProfile.lean')
    hashes['showcase/checking/layout-image.selection'] = digest(ROOT/'showcase/checking/layout-image.selection')
    result = {'protected_sources':len(sources),'changed_sources':changed,
        'protected_olean_parts':len(oleans),'changed_olean_parts':changed_oleans,
        'generator_byte_identical':before == after,'byte_identical_public_source_spans':spans,
        'structural_statement_pairs':len((RAW/'statement-pairs.tsv').read_text().splitlines()),
        'maximum_file_lines':largest,'forbidden_source_files':forbidden,
        'delivered_sha256':hashes}
    (RAW/'validation.json').write_text(json.dumps(result,indent=2)+'\n')
    print(json.dumps({k:v for k,v in result.items() if k != 'delivered_sha256'},indent=2))
    assert not changed and not changed_oleans and not forbidden and largest[0] < 1500


if __name__ == '__main__':
    main()
