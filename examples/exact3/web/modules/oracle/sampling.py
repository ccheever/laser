"""Repeat only edited sources. Never mix old results into the current pin's counts."""
import csv, hashlib, json, os
from pathlib import Path

def fingerprint(group,compiler):
    inputs=[*sorted(group),*sorted(Path('vendor').rglob('*.lsrk')),
            'oracle/private.lsrk','oracle/wire.tsv','oracle/vectors.jsonl',
            'oracle/vectors.py','oracle/wasm.mjs','oracle/stage.py',
            '../types.lsrk','../shared/file_map.lsrk','../sanitize/sanitize.lsrk']
    hashes={str(p):hashlib.sha256(Path(p).read_bytes()).hexdigest() for p in inputs}
    return hashlib.sha256(json.dumps([compiler,hashes],sort_keys=True).encode()).hexdigest()

def retained():
    # Archive older evidence under its original pin. It is never promoted to
    # the current sweep. Append-only cases in this revision affect three files.
    meta=Path('oracle/retained.json')
    record=json.loads(meta.read_text())
    def digest(p):
        return hashlib.sha256(Path(p).read_bytes()).hexdigest()
    def prior(p,limit):
        return hashlib.sha256(Path(p).read_bytes()[:limit]).hexdigest()
    if record['rust_pin']!=os.environ['EXACT3_PIN']: return {},{}
    for path,h in {**record['vendors'],**record['reviewed_inputs']}.items():
        if digest(path)!=h: return {},{}
    for path,(limit,h) in record['inputs'].items():
        assert prior(path,limit)==h
    limit,h=record['legacy_tests']
    assert prior('oracle/private.lsrk',limit)==h
    old={}
    pins={}
    def read(p,h):
        assert digest(p)==h
        with Path(p).open() as f: return list(csv.DictReader(f,delimiter='\t'))
    rows=read('oracle/335a4d45-mutations.tsv',record['samples'])
    assert len(rows)==record['summary']['sampled']
    for name,h in record['sources'].items():
        if name in ('message.lsrk','idna.lsrk','preview.lsrk'): continue
        if Path(name).is_file() and digest(name)==h:
            old[name]=[r for r in rows if r['file']==name]
            pins[name]=record['compiler_pin']
            assert old[name]
    pub=record['publication']
    if digest('publication.lsrk')==pub['source']:
        old['publication.lsrk']=read(pub['pattern'],pub['samples'])
        pins['publication.lsrk']=pub['compiler_pin']
    return old,pins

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
    archives=[counts({name:v for name,v in old.items() if pin[name]==key},key) for key in sorted(set(pin.values()))]
    return dict(seed=1241,retained=archives,archive_sha256=hashlib.sha256(Path('oracle/retained.json').read_bytes()).hexdigest(),
                current=counts(fresh,os.environ['K_PIN']),current_sha256=fingerprint(fresh,os.environ['K_PIN']))

if __name__=='__main__':
    print(summarize(Path(os.environ['TMPDIR'])))
