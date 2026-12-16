"""Check the frozen mutation records without charging another sweep."""
import csv
import hashlib
import json
from pathlib import Path

def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def inputs():
    # verify_vendor independently checks every file against vendor.tsv.
    files = ['modules','check.sh','oracle/vendor.tsv','oracle/vectors.txt',
             'oracle/replay.lsrk','oracle/audit.lsrk','oracle/probe.py',
             'oracle/check.py','oracle/library.py','oracle/audit.py',
             'oracle/named.py','oracle/receipts.py','oracle/mutations.tsv',
             'oracle/review-pins.tsv','oracle/review.tsv','mutation-survivors.tsv',
             'oracle/named.json']
    files += sorted(map(str,Path('.').glob('*.lsrk')))
    return {f:sha(f) for f in files}

def rows(path):
    with open(path) as stream:
        return list(csv.DictReader(stream,delimiter='\t'))

def verify(pin):
    receipt = json.loads(Path('oracle/sweeps.json').read_text())
    assert pin == receipt['compiler'], 'review the compiler pin before reusing mutation results'
    actual = inputs()
    assert actual == receipt['inputs'], sorted(k for k in actual if actual[k]!=receipt['inputs'].get(k))
    modules = {p.name for p in Path('.').glob('*.lsrk')}
    pins = rows('oracle/review-pins.tsv')
    assert len(modules)==len(pins) and {r['file'] for r in pins}==modules
    samples = rows('oracle/review.tsv')
    equivalents = {(r['file'],r['line'],r['was'],r['became'])
                   for r in rows('mutation-survivors.tsv') if r['reason'].strip()}
    history = receipt['history']
    total = 0
    for row in pins:
        name = row['file']
        assert row['sha256']==actual[name]
        origin = receipt['sources'][name]
        if origin == 'refreshed':
            assert row['compiler']==pin
        else:
            assert history[origin]['compiler']==row['compiler']
            assert history[origin]['inputs'][name]==actual[name]
        subset = [s for s in samples if s['file']==name]
        assert 0<len(subset)==int(row['sampled'])<=40
        assert int(row['refused'])==sum(s['result']=='refused' for s in subset)
        lines = Path(name).read_text().splitlines()
        for s in subset:
            assert s['source']==lines[int(s['line'])-1].strip()
            if s['result']!='refused':
                assert s['result']=='SURVIVED' and (name,s['line'],s['was'],s['became']) in equivalents
        total += len(subset)
    assert total==len(samples)
    named = json.loads(Path('oracle/named.json').read_text())
    assert list(named)==Path('oracle/mutations.tsv').read_text().splitlines()
    for change, record in named.items():
        assert record['source'] in ('refreshed',receipt['named_history'])
        prefix = 'test_pt_'+change.split('\t')[0]+'_'
        assert any(test.startswith(prefix) for test in record['failed'])
    return dict(receipt_sha256=sha('oracle/sweeps.json'),sampled=total,
                refused=sum(s['result']=='refused' for s in samples),
                named=len(named),rerun=False,modules=len(pins))
