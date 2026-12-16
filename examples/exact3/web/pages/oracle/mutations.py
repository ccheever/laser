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

def sweep(work):
    # Update 7 retains a previous sweep only for unchanged production files.
    import hashlib,json,subprocess
    old=json.loads(Path('oracle/retained.json').read_text())
    files=sorted(Path('.').glob('*.lsrk'))
    fresh=[p for p in files if p.name not in old or
           old[p.name]['sha256']!=hashlib.sha256(p.read_bytes()).hexdigest()]
    command=['bash','oracle/mutate.sh',*(p.name for p in fresh)]
    if fresh and os.environ.get('PAGES_PRECOMPUTED')!='1':
        subprocess.run(command,check=True)
    by_file={}
    seeds=[]
    for p in files:
        sha=hashlib.sha256(p.read_bytes()).hexdigest()
        if p in fresh:
            records=outcomes(p,int(os.environ.get('KMUTATE_MAX','40')))
            pin=os.environ['K_PIN']
            action='kmutate with check.py mutant'
            for r in records:
                assert p.read_text().splitlines()[int(r['line'])-1].strip()==r['source']
        else:
            entry=old[p.name]
            pin=entry['compiler_pin']
            records=entry['seeds']
            action=entry['command']
        by_file[p.name]=dict(sha256=sha,compiler_pin=pin,command=action,
                             retained=p not in fresh,attempts=len(records))
        seeds.extend(records)
    return dict(command=' '.join(command),by_file=by_file,seeds=seeds)
