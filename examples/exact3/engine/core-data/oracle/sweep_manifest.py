"""Bind archived samples and fresh sweeps to their evidence and replay inputs."""
import csv, hashlib, json, os, sys
from pathlib import Path

MANIFEST=Path('oracle/sweep-hashes.json')

def digest(data):
    return hashlib.sha256(data).hexdigest()

def fingerprint(obj):
    return digest(json.dumps(obj,sort_keys=True,separators=(',',':')).encode())

def table(path):
    with Path(path).open() as stream:
        return list(csv.DictReader(stream,delimiter='\t'))

def inventory():
    # Include every vendor file, even when the join selects one declaration.
    paths=set()
    for pattern in ('vendor/**/*','*.lsrk','shared/*.lsrk','order','hosted','oracle/*.lsrk','oracle/*.txt',
                    'oracle/*.py','oracle/*.js','oracle/*.rs','oracle/adapter/*.py',
                    'oracle/adapter/*.rs','oracle/*.tsv','oracle/mutations/*.tsv',
                    'oracle/expected*.json','oracle/base.sha256','mutation-survivors.tsv','check.sh'):
        paths.update(p for p in Path('.').glob(pattern) if p.is_file())
    files={str(p):digest(p.read_bytes()) for p in sorted(paths)}
    inputs={p:h for p,h in files.items() if not p.endswith('.tsv')}
    shared=fingerprint(inputs)
    pins=table('oracle/mutation-pins.tsv')
    assert sorted(r['file'] for r in pins)==sorted([str(p) for p in Path('.').glob('*.lsrk')]+['shared/core_data.lsrk'])
    replay=table('oracle/mutation-replay.tsv')
    reasons=table('mutation-survivors.tsv')
    entries={}
    for row in pins:
        path=row['file']
        raw='oracle/mutations/'+Path(path).stem+'.tsv'
        sample=table(raw)
        assert len(sample)==int(row['attempts']),path
        survivors=[r for r in sample if r['result']=='SURVIVED']
        assert len(survivors)==int(row['initial_survivors']),path
        assert all(r['file']==path and r['result'] in ('SURVIVED','refused') for r in sample)
        for r in survivors:
            matches=[s for s in replay if all(s[k]==r[k] for k in ('file','was','became'))]
            assert matches,(path,r)
            for s in matches:
                if s['result']=='survived':
                    assert any(all(e[k]==s[k] for k in ('file','line','column','was','became'))
                               and e['reason'].strip() for e in reasons),s
                else:
                    assert s['result'] in ('failed-test','failed-abi-test')
        # Old samples keep their original compiler and are not credited
        # as reruns on this checkout. The inventory pins today's replay.
        record=dict(pin=row['compiler_pin'],source=files[path],result=files[raw],
                    attempts=len(sample),survivors=len(survivors),
                    sample='fast-seed-29' if len(sample)==40 else 'archived')
        record['replay_sha256']=fingerprint([record,shared])
        entries[path]=record
    return dict(input_sha256=shared,files=files,entries=entries)

def verify(pin):
    recorded=json.loads(MANIFEST.read_text())
    actual=inventory()
    if recorded!=actual:
        changed=[k for k in recorded['files'].keys()|actual['files'].keys()
                 if recorded['files'].get(k)!=actual['files'].get(k)]
        raise ValueError(('mutation evidence or replay inputs changed',sorted(changed)))
    fresh=[r for r in actual['entries'].values() if r['sample']!='archived']
    assert fresh and all(r['pin']==pin for r in fresh)
    return dict(manifest_sha256=digest(MANIFEST.read_bytes()),input_sha256=actual['input_sha256'],
                current_files=len(fresh),current_attempts=sum(r['attempts'] for r in fresh),
                archived_files=len(actual['entries'])-len(fresh))

if __name__=='__main__':
    if sys.argv[1:]==['--record']:
        MANIFEST.write_text(json.dumps(inventory(),indent=2,sort_keys=True)+'\n')
    print(verify(os.environ.get('K_PIN') or os.environ['LASER_PIN']))
