"""Repeat only edited sources. Never mix old results into the current pin's counts."""
import csv, hashlib, json, os
from pathlib import Path

def retained():
    record=json.loads(Path('oracle/retained.json').read_text())
    samples=Path('oracle/335a4d45-mutations.tsv')
    def digest(p):
        return hashlib.sha256(p.read_bytes()).hexdigest()
    assert record['samples']==digest(samples)
    if record['rust_pin']!=os.environ['EXACT3_PIN']: return {},None
    if any(digest(Path('oracle')/p)!=h for p,h in record['vectors'].items()): return {},None
    with samples.open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert len(rows)==record['summary']['sampled']
    old={}
    for name,h in record['sources'].items():
        if Path(name).is_file() and digest(Path(name))==h:
            old[name]=[r for r in rows if r['file']==name]
            assert old[name]
    return old,record['compiler_pin']

def summarize(tmp):
    path=Path('mutation-results.tsv')
    entries=[]
    old,pin=retained()
    fresh={}
    for p in sorted(Path.cwd().glob("*.lsrk")):
        if p.name in old:
            rows=old[p.name]
        else:
            with (tmp/(p.stem+'.tsv')).open() as file:
                rows=list(csv.DictReader(file,delimiter='\t'))
            fresh[p.name]=rows
        assert rows,p
        lines=p.read_text().splitlines()
        for row in rows:
            assert row['file']==p.name and row['source'].strip()==lines[int(row['line'])-1].strip(),row
        entries.extend(rows)
    with path.open('w') as out:
        writer=csv.DictWriter(out,list(entries[0]),delimiter='\t',lineterminator='\n')
        writer.writeheader()
        writer.writerows(entries)
    def counts(group,compiler):
        data=[r for rows in group.values() for r in rows]
        return dict(compiler_pin=compiler,files=sorted(group),sampled=len(data),
                    refused=sum(r['result']=='refused' for r in data))
    return dict(seed=1241,retained=counts(old,pin),current=counts(fresh,os.environ['K_PIN']))

if __name__=='__main__':
    print(summarize(Path(os.environ['TMPDIR'])))
