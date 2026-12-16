"""Bind the template mutation results to the tested programs and vectors."""
from collections import Counter
import csv
import hashlib
import json
from pathlib import Path

HERE = Path(__file__).resolve().parents[1]
INPUTS = {
    'clock': ('replay', ['clock']),
    'turns': ('turns', ['calls', 'edges', 'writes']),
    'forged': ('route', ['route']),
}


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def inputs(stage, program):
    template, names = INPUTS[stage]
    file = 'oracle/' + template + '.lsrk'
    vectors = ['oracle/' + name + '.tsv' for name in names]
    # Digest the assembled provider as well as the generated tests. This
    # includes the exact projection selected from the shared session tree.
    scripts = [HERE / 'check.sh', HERE.parent / 'oracle/parity_report.py',
               HERE.parent / 'oracle/wasm.js', HERE.parent / 'session/oracle/source.py']
    scripts += [HERE / 'oracle' / (s + '.py') for s in
                ['check', 'identity', 'suite', 'edges', 'values', 'font', 'route', 'bounds', 'sweeps']]
    return dict(file=file, sha256=sha(HERE/file), stage=stage,
                program_sha256=hashlib.sha256(program.encode()).hexdigest(),
                vector_files={v: sha(HERE/v) for v in vectors},
                scripts={p.relative_to(HERE.parent).as_posix(): sha(p) for p in scripts},
                vendor={p.relative_to(HERE).as_posix(): sha(p)
                        for p in sorted((HERE/'vendor').rglob('*')) if p.is_file()})


def verify(report, programs):
    manifest = json.loads((HERE/'mutation-manifest.json').read_text())
    assert manifest['compiler'] == report['compiler']
    table = HERE/'mutation-results.tsv'
    survivors = HERE/'mutation-survivors.tsv'
    assert sha(table) == manifest['table_sha256']
    assert sha(survivors) == manifest['survivors_sha256']
    with table.open() as stream:
        rows = list(csv.DictReader(stream, delimiter='\t'))
    with survivors.open() as stream:
        notes = list(csv.DictReader(stream, delimiter='\t'))
    def key(row):
        return tuple(row[k] for k in ('file', 'line', 'was', 'became'))
    assert Counter(key(r) for r in rows if r['result'] == 'SURVIVED') == Counter(key(r) for r in notes if r['reason'])
    assert Counter(s['stage'] for s in manifest['sweeps']) == Counter(INPUTS.keys())
    for sweep in manifest['sweeps']:
        stage = sweep['stage']
        for k, value in inputs(stage, programs[stage]).items():
            if sweep[k] != value:
                raise ValueError(f'Changed mutation input {stage} {k}')
        results = Counter(r['result'] for r in rows if r['file'] == 'session_cases/' + sweep['file'])
        assert results == sweep['results'] and 0 < sum(results.values()) <= 40
        assert set(results) <= {'refused', 'SURVIVED'}
    report['mutation_sweeps'] = dict(manifest_sha256=sha(HERE/'mutation-manifest.json'),
                                     attempted=len(rows), survived=len(notes))


def base(report):
    latest = sorted((HERE.parents[2]/'base/snapshot').glob('[0-9][0-9][0-9]'))[-1]
    checked = {}
    for root in [HERE.parent/'vendor/base', HERE/'vendor/engine/core-route/vendor/base']:
        for path in sorted(root.rglob('*')):
            if not path.is_file() or path.name == 'INDEX.md':
                continue
            rel = path.relative_to(root)
            if rel.parts[0].isdigit():
                rel = Path(*rel.parts[1:])
            if path.read_bytes() != (latest/rel).read_bytes():
                raise ValueError(f'{path} differs from base snapshot {latest.name}')
            checked[path.relative_to(HERE.parent).as_posix()] = sha(path)
    assert checked
    report['base'] = dict(snapshot=latest.name, files=checked)
    print('Matched', len(checked), 'base files to snapshot', latest.name, flush=True)
