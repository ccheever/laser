"""Fingerprint the inputs to a sweep without depending on a Git checkout."""
import csv, hashlib, json, os
from pathlib import Path

# All leaves read the join order and stage the same side modules. Include
# even the ones an individual compiler invocation might prune.
def digest(data):
    return hashlib.sha256(data).hexdigest()

def group(files):
    hashes={str(path):digest(path.read_bytes()) for path in sorted(files) if path.is_file()}
    assert hashes
    return digest(json.dumps(hashes,sort_keys=True,separators=(',',':')).encode())

def fingerprint(unit,pin):
    oracle=Path('oracle')
    web=Path('..')
    shared=[web/p for p in ('types.lsrk','pages/root.lsrk','embed/route_embed.lsrk',
            'sanitize/sanitize.lsrk','output/document.lsrk','output/delivery.lsrk',
            'history/bytes.lsrk','history/route_window.lsrk','history/tab_keys.lsrk',
            'shared/file_map.lsrk')]
    shared+=list((web/'sanitize/vendor/contract').glob('*.lsrk'))
    scripts=[oracle/p for p in ('mutate.py','mutations.sh','fast.py','test_report.py',
             'stage.py','tag_test.py','vectors.py','policy.py','identity.py','refusal.py')]
    local=[Path('order'),*Path('.').glob('*.lsrk')]
    vectors=[p for p in oracle.iterdir() if p.suffix in ('.tsv','.jsonl','.lsrk')]
    return dict(source=digest(Path(unit+'.lsrk').read_bytes()),local=group(local),
                scripts=group(scripts),shared=group(shared),vendor=group(Path('vendor').rglob('*')),
                vectors=group(vectors),compiler=digest(pin.encode()))

def verify():
    records=json.loads(Path('mutations.json').read_text())
    assert set(records)=={p.stem for p in Path('.').glob('*.lsrk')}
    for unit,row in records.items():
        assert row['seeded']==sum(row['results'].values())
        pin=row['compiler_pin']
        inputs=fingerprint(unit,pin)
        expected=row.get('checkout_sha256',row['inputs_sha256'])
        assert inputs==expected,(unit,[k for k in inputs if inputs[k]!=expected.get(k)])
        assert row['inputs_sha256']['compiler']==digest(pin.encode())
        assert row['inputs_sha256']['source']==inputs['source']
        if 'reconstructed_at' in row:
            print(unit,'historical sample',pin[:10],row['reconstructed_at'])
        else:
            assert pin==os.environ['K_PIN'],(unit,'compiler changed',pin)
            assert unit=='files'
            for k in inputs:
                if k!='vectors':
                    assert inputs[k]==row['inputs_sha256'][k],k
            assert digest(Path('oracle/files.lsrk').read_bytes())==row['tests_sha256']
            assert digest(Path('oracle/file_regressions.py').read_bytes())==row['regression_script_sha256']
            report=Path('file-sweep.tsv')
            assert digest(report.read_bytes())==row['sweep_sha256']
            edits=list(csv.DictReader(report.open(),delimiter='\t'))
            assert len(edits)==row['seeded']
            survivors=[int(e['line']) for e in edits if e['result']=='SURVIVED']
            assert len(survivors)==row['results']['SURVIVED']
            assert sorted(survivors)==sorted(row['regression_lines']+row['equivalent_lines'])
            print(unit,'verified sweep and regression inputs',pin[:10])

if __name__=='__main__':
    verify()
