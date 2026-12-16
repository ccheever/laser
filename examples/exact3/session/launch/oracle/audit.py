"""Keep sampled sweeps distinct from the targeted regressions rerun each time."""
import csv
import json
from fingerprint import key, manifest
from pathlib import Path


def sweeps():
    results={}
    recorded=json.loads(manifest.read_text())
    for name in Path('sources.order').read_text().splitlines():
        if name.startswith('vendor/'):
            continue
        assert recorded[name]==key(name), 'stale sweep for '+name
        tsv=Path('oracle')/(Path(name).stem+'.tsv')
        with tsv.open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        assert rows and all(r['file']==name for r in rows)
        source=Path(name).read_text().splitlines()
        survived=[]
        for r in rows:
            assert source[int(r['line'])-1].strip()==r['source'].strip()
            if r['result']=='SURVIVED':
                survived.append(dict(line=int(r['line']),was=r['was'],change=r['became']))
            else:
                assert r['result']=='refused',r
        results[name]=dict(**recorded[name],sampled=len(rows),initially_refused=len(rows)-len(survived),
                           initial_survivors=survived)
        updated=tsv.parent/'retested'/tsv.name
        if updated.exists():
            with updated.open() as f:
                repeat=list(csv.DictReader(f,delimiter='\t'))
            def keys(table):
                return [(r['file'],r['line'],r['was'],r['became'],r['source']) for r in table]
            assert keys(repeat)==keys(rows)
            assert all(r['result'] in ('refused','SURVIVED') for r in repeat)
            results[name]['retested_refused']=sum(r['result']=='refused' for r in repeat)
            results[name]['remaining']=[dict(line=int(r['line']),was=r['was'],change=r['became'])
                                        for r in repeat if r['result']=='SURVIVED']
    with Path('mutation-survivors.tsv').open() as f:
        ledger=list(csv.DictReader(f,delimiter='\t'))
    assert all(row['reason'].strip() for row in ledger)
    missing={(name,m['line'],m['was'],m['change']) for name,data in results.items()
             for m in data.get('remaining',data['initial_survivors'])}
    assert missing=={(row['file'],int(row['line']),row['was'],row['became']) for row in ledger},missing
    return results
