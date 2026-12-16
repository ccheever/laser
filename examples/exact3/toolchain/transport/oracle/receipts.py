"""Content receipts for the K-only rejection stages. Paths are crate relative."""
import csv
import hashlib
import json
import os
from pathlib import Path

root = Path(__file__).resolve().parents[2]
group = root/'transport'
oracle = group/'oracle'
receipt = oracle/'sweeps.json'
pins = oracle/'sweep-pins.tsv'
outcomes = oracle/'mutation-sweep.tsv'


def digest(data):
    return hashlib.sha256(data).hexdigest()


def hashes(paths):
    return {str(p.relative_to(root)): digest(p.read_bytes()) for p in sorted(set(paths))}


def dependencies():
    paths = list((root/'vendor').rglob('*.lsrk')) + list((root/'shared').rglob('*.lsrk'))
    paths += [root/item for item in ('types.lsrk','archive/parts.lsrk','payload/policy.lsrk',
              'GROUPS.tsv','oracle/source.py','oracle/sdk.py')]
    paths += [group/'order',group/'check.sh',*group.glob('*.lsrk')]
    paths += [oracle/item for item in ('replay.lsrk','guards.lsrk','vectors.jsonl','assembly.py','focus.py',
              'emit.py','check.py','reference.py','receipts.py','sweep.sh')]
    return dict(compiler=os.environ['K_PIN'], inputs=hashes(paths))


def vendor():
    base = root.parent/'base/snapshot'
    newest = max((p for p in base.iterdir() if p.is_dir() and p.name.isdigit()), key=lambda p:int(p.name))
    paths = list((root/'vendor/base').glob('*.lsrk')) + list((root/'vendor/api').glob('*.lsrk'))
    paths += [root/'vendor'/p for p in ('trust/field.lsrk', 'trust/ed25519.lsrk',
                                      'trust/origin.lsrk', 'crypto/sha512.lsrk')]
    upstream = {'base': newest, 'api': root/'api', 'trust': root.parent/'trust',
                'crypto': root.parent/'data/crypto'}
    for path in paths:
        original = upstream[path.parent.name]/path.name
        assert path.read_bytes() == original.read_bytes(), f'refresh {path} from {original}'
    print('transport dependencies match upstream by content, base',newest.name,flush=True)
    return dict(base=newest.name,files=hashes(paths))


def tsv(file):
    with file.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))


def write(file,rows):
    with file.open('w') as f:
        writer = csv.DictWriter(f, fieldnames=rows[0].keys(), delimiter='\t', lineterminator='\n')
        writer.writeheader()
        writer.writerows(rows)


def saved():
    return json.loads(receipt.read_text()) if receipt.exists() else {}


def sample_data(file):
    return [row for row in tsv(outcomes) if row['file']==file]


def record(name, path):
    file = 'transport/'+name+'.lsrk'
    rows = tsv(path)
    assert len(rows)==40 and all(r['file']==file and r['result'] in ('refused','SURVIVED') for r in rows)
    refused = sum(r['result']=='refused' for r in rows)
    row = dict(file=file,compiler=os.environ['K_PIN'],source_sha256=digest((root/file).read_bytes()),
               refused=refused,survived=len(rows)-refused)
    write(pins,[r for r in tsv(pins) if r['file']!=file]+[row])
    write(outcomes,[r for r in tsv(outcomes) if r['file']!=file]+rows)
    data=saved()
    data[file]=dict(inputs_sha256=digest(json.dumps(dependencies(),sort_keys=True).encode()),
                    outcomes_sha256=digest(json.dumps(rows,sort_keys=True).encode()))
    data['dependencies']=dependencies()
    receipt.write_text(json.dumps(data,sort_keys=True,indent=2)+'\n')


def current(name):
    file='transport/'+name+'.lsrk'
    data=saved()
    return data.get(file)==dict(inputs_sha256=digest(json.dumps(dependencies(),sort_keys=True).encode()),
                                outcomes_sha256=digest(json.dumps(sample_data(file),sort_keys=True).encode()))


def verify():
    data=saved()
    assert data['dependencies']==dependencies(), 'stale transport sweep inputs'
    # Keep the original hashes of earlier passes when only another
    # family's guards changed. Never reissue those samples as new.
    archives=[json.loads((oracle/f'sweeps-{name}.json').read_text()) for name in ('audit','previous')]
    for key, value in archives[0]['dependencies']['inputs'].items():
        if key not in ('transport/oracle/receipts.py','transport/oracle/guards.lsrk','transport/oracle/sweep.sh'):
            assert data['dependencies']['inputs'][key]==value, key
    known={r['file']:r for r in tsv(root/'oracle/sweep-pins.tsv')+tsv(pins)}
    samples={}
    reasons=set()
    for folder in [root,group]:
        path=folder/'mutation-survivors.tsv'
        if path.exists():
            reasons.update((r['file'],r['line'],r['was'],r['became']) for r in tsv(path) if r['reason'].strip())
    for path in group.glob('*.lsrk'):
        file=str(path.relative_to(root))
        pin=known[file]
        assert pin['source_sha256']==digest(path.read_bytes()), file
        rows=sample_data(file)
        assert len(rows)==int(pin['refused'])+int(pin['survived'])>0
        assert sum(r['result']=='refused' for r in rows)==int(pin['refused'])
        for row in rows:
            if row['result']=='SURVIVED':
                assert (file,row['line'],row['was'],row['became']) in reasons, row
            else:
                assert row['result']=='refused'
            assert path.read_text().splitlines()[int(row['line'])-1].strip()==row['source'].strip()
        assert pin['compiler']==os.environ['K_PIN'], file
        if file in data:
            assert current(path.stem), file
        elif any(file in archive for archive in archives):
            previous=next(archive for archive in archives if file in archive)
            inputs=previous['dependencies']
            assert inputs['compiler']==pin['compiler'] and inputs['inputs'][file]==pin['source_sha256']
            assert previous[file]==dict(inputs_sha256=digest(json.dumps(inputs,sort_keys=True).encode()),
                                        outcomes_sha256=digest(json.dumps(rows,sort_keys=True).encode()))
        else:
            assert len(rows)==6, 'only legacy samples can lack an input receipt'
        samples[file]=dict(pin, historical=file not in data,
                           receipt=next((entry[file] for entry in [data,*archives] if file in entry),None))
    return dict(manifest=digest(receipt.read_bytes()), samples=samples)


if __name__=='__main__':
    import sys
    if sys.argv[1]=='current':
        sys.exit(0 if current(sys.argv[2]) else 1)
    if sys.argv[1]=='record':
        record(sys.argv[2], Path(sys.argv[3]))
    if sys.argv[1]=='verify':
        print(len(verify()['samples']),'file receipts checked')
