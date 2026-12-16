"""Verify the inputs to the archived mutation samples, without replaying them.

Historical runs are identified by their own compiler and archive. A changed
dependency or compiler does not silently turn an old count into a current one.
"""
import csv
import hashlib
import json
from pathlib import Path


def digest(data):
    return hashlib.sha256(data).hexdigest()


def snapshot(root, modules):
    def file(path):
        return digest((root/path).read_bytes())

    def tree(paths):
        files={str(p.relative_to(root)):digest(p.read_bytes()) for p in paths}
        return digest(json.dumps(files,sort_keys=True).encode())

    vectors=(root/'oracle/vectors.tsv').read_bytes().splitlines(keepends=True)
    return {
        'local_k':tree(root.glob('*.lsrk')),
        'vendor_k':tree((root/'vendor').rglob('*.lsrk')),
        'scripts':{name:file('oracle/'+name) for name in ('replay.py','fault.py','run.js')},
        'tests':file('oracle/probes.lsrk'),
        'vectors':file('oracle/vectors.tsv'),
        'modules':{
            name:dict(source=file(name+'.lsrk'),vectors=digest(b''.join(
                line for line in vectors if line.startswith(name.encode()+b'\t'))))
            for name in sorted(modules)
        },
    }


def verify(root, compiler):
    manifest=json.loads((root/'oracle/mutation-inputs.json').read_text())
    log=root/'oracle/mutations.tsv'
    assert digest(log.read_bytes())==manifest['results']
    with log.open() as f:
        samples=list(csv.DictReader(f,delimiter='\t',quoting=csv.QUOTE_NONE))
    pins={Path(row['file']).stem:row['compiler'] for row in samples}
    current=snapshot(root,pins)
    for key,value in current.items():
        assert value==manifest['checkout'][key],f'changed mutation input: {key}'
    history={}
    for run in manifest['archives']:
        historical=run['inputs']
        for name,data in historical['modules'].items():
            assert name not in history and pins[name]==run['compiler']
            assert data==current['modules'][name],f'changed K or vectors: {name}'
            history[name]=run['compiler']
    assert pins==history
    for row in samples:
        assert pins[Path(row['file']).stem]==row['compiler']
    return dict(samples=len(samples),modules=len(pins),pins=history,
                current_compiler=compiler,manifest_sha256=digest((root/'oracle/mutation-inputs.json').read_bytes()),
                scope='Historical sweeps. No current sweep claimed for changed peers or compiler.')


def loan_inputs(root, initial_lines):
    paths = ['shared/stamp_loans.lsrk', 'oracle/loan_client.lsrk', 'oracle/loan_check.py',
             'oracle/run.js', 'oracle/loan-mutations.tsv']
    inputs = {name: digest((root / name).read_bytes()) for name in paths}
    client = (root / 'oracle/loan_client.lsrk').read_bytes().splitlines(keepends=True)
    inputs['initial_client'] = digest(b''.join(client[:initial_lines]))
    return inputs


def verify_loans(root, compiler):
    # The first sweep used the client up to the appended boundary test.
    # Keep the initial verdicts intact and track the exact survivor separately.
    manifest = json.loads((root / 'oracle/loan-inputs.json').read_text())
    assert manifest['inputs'] == loan_inputs(root, manifest['initial_lines'])
    with (root / 'oracle/loan-mutations.tsv').open() as f:
        rows = list(csv.DictReader(f, delimiter='\t', quoting=csv.QUOTE_NONE))
    assert len(rows) == 40 and sum(r['result'] == 'refused' for r in rows) == 39
    survivor, = [r for r in rows if r['result'] == 'SURVIVED']
    assert (survivor['line'], survivor['was'], survivor['became']) == ('157', 'or', 'and')
    source = (root / 'shared/stamp_loans.lsrk').read_text().splitlines()
    assert source[156].strip() == survivor['source']
    return dict(samples=len(rows), first_refused=39, replay=manifest['replay'],
                compiler=manifest['compiler'], current_compiler=compiler,
                manifest_sha256=digest((root / 'oracle/loan-inputs.json').read_bytes()))
