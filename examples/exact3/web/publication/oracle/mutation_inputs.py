"""Fingerprint the inputs to a sweep without depending on a Git checkout."""
import csv, hashlib, json, os
from pathlib import Path

# All leaves read the join order and stage the same side modules. Include
# even the ones an individual compiler invocation might prune.
def digest(data):
    return hashlib.sha256(data).hexdigest()

def group(files,original=None):
    original=original or {}
    hashes={str(path):digest(original.get(str(path),path.read_bytes())) for path in sorted(files) if path.is_file()}
    assert hashes
    return digest(json.dumps(hashes,sort_keys=True,separators=(',',':')).encode())

def fingerprint(unit,pin,prior=False):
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
    original={}
    if prior:
        # The only two existing sweep inputs extended by handoff.
        local.remove(Path('handoff.lsrk'))
        vectors.remove(oracle/'handoff.lsrk')
        original['order']=Path('order').read_bytes().removesuffix(b'handoff.lsrk\n')
        driver=(oracle/'mutate.py').read_bytes()
        start=driver.index(b"elif unit=='handoff':")
        original['oracle/mutate.py']=driver[:start]+driver[driver.index(b"elif unit=='bundle':",start):]
    return dict(source=digest(Path(unit+'.lsrk').read_bytes()),local=group(local,original),
                scripts=group(scripts,original),shared=group(shared),vendor=group(Path('vendor').rglob('*')),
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
            assert unit in ('files','handoff')
            sweep=fingerprint(unit,pin,prior=(unit=='files'))
            if unit=='files':
                assert sweep==row['before_handoff']
            for k in sweep:
                if k!='vectors':
                    assert sweep[k]==row['inputs_sha256'][k],k
            assert digest(Path('oracle',unit+'.lsrk').read_bytes())==row['tests_sha256']
            assert digest(Path('oracle',unit.removesuffix('s')+'_regressions.py').read_bytes())==row['regression_script_sha256']
            report=Path(unit.removesuffix('s')+'-sweep.tsv')
            assert digest(report.read_bytes())==row['sweep_sha256']
            edits=list(csv.DictReader(report.open(),delimiter='\t'))
            assert len(edits)==row['seeded']
            survivors=[int(e['line']) for e in edits if e['result']=='SURVIVED']
            assert len(survivors)==row['results']['SURVIVED']
            assert sorted(survivors)==sorted(row['regression_lines']+row['equivalent_lines'])
            print(unit,'verified sweep and regression inputs',pin[:10])

if __name__=='__main__':
    verify()
