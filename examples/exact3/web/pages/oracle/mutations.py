"""Retain the actual outcome. Allow only documented equivalent source edits."""
import csv
import os
from pathlib import Path


def outcomes(path, requested):
    def rows(file):
        with Path(file).open() as f:
            return list(csv.DictReader(f, delimiter='\t'))
    fields = ('file','line','was','became','source')
    allowed = {tuple(r[k] for k in fields):r['reason'] for r in rows('mutation-survivors.tsv')}
    records = rows(Path(os.environ['TMPDIR'])/(path.name+'.tsv'))
    assert len(records)==requested, (path, len(records), requested)
    for r in records:
        assert r['file']==path.name
        if r['result']=='refused':
            continue
        key=tuple(r[k] for k in fields)
        assert r['result']=='SURVIVED' and allowed.get(key),r
        assert path.read_text().splitlines()[int(r['line'])-1].strip()==r['source']
        r['equivalence']=allowed[key]
    return records


if __name__=='__main__':
    import sys
    records=outcomes(Path(sys.argv[1]),int(sys.argv[2]))
    assert int(sys.argv[3])==int(any(r['result']=='SURVIVED' for r in records))

def digest(data):
    import hashlib
    return hashlib.sha256(data).hexdigest()


def fingerprints(path):
    # Only pages, debug and these imports are linked into the mutant.
    # Route, plan & location builds have their own drift checks at stage_k.
    scripts=['check.py','fragments.py','observed.py','known.py','limits.py',
             'mutate.sh','mutant.py','stage.py','wasm.mjs','mutations.py']
    vectors=[*Path('oracle').glob('*.tsv'),Path('oracle/private.lsrk'),Path('oracle/audit.lsrk')]
    guard=Path('oracle/guards')/path.name
    if guard.exists(): vectors.append(guard)
    return {group:{str(p):digest(p.read_bytes()) for p in sorted(paths)}
            for group,paths in {
                'implementation':[path],
                'shared':[Path('common.lsrk'),Path('../types.lsrk'),Path('../shared/file_map.lsrk'),Path('vendor/plan/debug.lsrk')],
                'base':list(Path('vendor/base').rglob('*.lsrk')),
                'scripts':[Path('oracle')/s for s in scripts],
                'vectors':vectors,
            }.items()}


def manifest_key(inputs):
    import json
    return digest(json.dumps(inputs,sort_keys=True).encode())


def record(path,records,action,run_inputs):
    inputs=fingerprints(path)
    for r in records:
        assert path.read_text().splitlines()[int(r['line'])-1].strip()==r['source']
    return dict(sha256=digest(path.read_bytes()),compiler_pin=os.environ['K_PIN'],
                command=action,inputs=inputs,run_inputs=run_inputs,
                inputs_sha256=manifest_key(inputs),seeds=records,results_sha256=manifest_key(records))


def sweep(work):
    import json,subprocess
    cache=Path('oracle/retained.json')
    old=json.loads(cache.read_text())
    by_file={}
    seeds=[]
    changed=[]
    for p in sorted(Path('.').glob('*.lsrk')):
        row=old.get(p.name,{})
        same=(row.get('compiler_pin')==os.environ['K_PIN'] and
              row.get('inputs')==fingerprints(p) and len(row.get('seeds',[]))==40)
        if not same:
            subprocess.run(['bash','oracle/mutate.sh',p.name],check=True)
            row=record(p,outcomes(p,40),'kmutate --fast --jobs 2 --max 40',
                       dict(linked=linked(),guards=guards()))
            old[p.name]=row
            changed.append(p.name)
        assert row['inputs_sha256']==manifest_key(row['inputs'])
        assert row['results_sha256']==manifest_key(row['seeds'])
        assert row['sha256']==digest(p.read_bytes())
        with Path('mutation-survivors.tsv').open() as f:
            equivalent=list(csv.DictReader(f,delimiter='\t'))
        for r in row['seeds']:
            assert r['file']==p.name
            assert p.read_text().splitlines()[int(r['line'])-1].strip()==r['source']
            assert r['result']=='refused' or (r['result']=='SURVIVED' and any(
                e['reason']==r.get('equivalence') and all(e[k]==r[k] for k in
                ('file','line','was','became','source')) for e in equivalent)),r
        by_file[p.name]={k:row[k] for k in ('sha256','compiler_pin','command','inputs_sha256','results_sha256')}
        by_file[p.name].update(retained=same,attempts=len(row['seeds']))
        seeds.extend(row['seeds'])
    if changed:
        cache.write_text(json.dumps(old,indent=2,sort_keys=True)+'\n')
    return dict(command=' '.join(['bash','oracle/mutate.sh',*changed]) if changed else 'verified retained hashes',
                by_file=by_file,seeds=seeds)


def linked():
    return {s:digest(Path(s).read_bytes()) for s in Path('order').read_text().splitlines()}


def guards():
    return {str(p):digest(p.read_bytes()) for p in Path('oracle/guards').glob('*.lsrk')}
