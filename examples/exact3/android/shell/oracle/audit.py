"""Check the saved sample in place. Run this script to renew stale rows in scratch."""
import csv, hashlib, json, os, subprocess, sys, tempfile
from pathlib import Path
from replay import modules, assemble, selected

table=Path('oracle/mutations.tsv')
manifest=Path('oracle/prior-sweep.json')
fields=['file','line','class','was','became','result','seconds','source']
names=[m for m in modules if not m.startswith('vendor/')]

def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t',quoting=csv.QUOTE_NONE))

def digest(data):
    return hashlib.sha256(data).hexdigest()

def signatures(work):
    program=assemble(work,True).read_text()
    scripts=['oracle/audit.py','oracle/replay.py','oracle/wasm.js','oracle/check.py','check.sh']
    dependencies=[Path(p) for p in scripts]+[Path('schema.lsrk')]
    dependencies.extend(p for p in sorted(Path('vendor').rglob('*')) if p.is_file())
    return dict(compiler=os.environ.get('K_PIN') or os.environ['LASER_PIN'],
                dependencies={str(p):digest(p.read_bytes()) for p in dependencies},
                files={m:dict(source=digest(Path(m+'.lsrk').read_bytes()),
                              replay=digest(selected(program,m).encode())) for m in names})

def rows_for(rows,name):
    return [r for r in rows if r['file']==name+'.lsrk']

def check_rows(name,rows):
    assert 0<len(rows)<=40,name
    lines=Path(name+'.lsrk').read_text().splitlines()
    explained=read(Path('mutation-survivors.tsv'))
    for row in rows:
        assert row['file']==name+'.lsrk' and row['source']==lines[int(row['line'])-1].strip(),row
        if row['result']=='refused':
            continue
        assert row['result']=='SURVIVED' and any(
            all(row[k]==s[k] for k in ('file','line','was','became')) and s['reason'].strip()
            for s in explained),row
    return sum(r['result']=='refused' for r in rows)

def stale(sig):
    old=json.loads(manifest.read_text())
    if old.get('ledger')!=digest(table.read_bytes()) or any(
            sig[key]!=old.get(key) for key in ('compiler','dependencies')):
        return names
    return [name for name in names if sig['files'][name]!=old['files'].get(name)]

def sampled(work):
    sig=signatures(work)
    invalid=stale(sig)
    assert not invalid,'Stale sweep. Run python3 oracle/audit.py for '+', '.join(invalid)
    saved=read(table)
    counts={m:check_rows(m,rows_for(saved,m)) for m in names}
    assert len(saved)==sum(len(rows_for(saved,m)) for m in names)
    assert set(names)==set(json.loads(manifest.read_text())['files'])
    refused=sum(counts.values())
    return dict(sampled=len(saved),refused=refused,refused_by_module=counts,
                equivalent=len(saved)-refused,source=str(table),rerun=[],
                compiler_by_module={m:sig['compiler'] for m in names},
                verified_manifest=digest(manifest.read_bytes()),
                regenerate='python3 oracle/audit.py')

def renew(work):
    sig=signatures(work)
    changed=stale(sig)
    if not changed:
        print('All sweep signatures match')
        return
    saved=read(table)
    for name in changed:
        output=work/(name+'.tsv')
        cmd=['kmutate',name+'.lsrk','--root','.','--max','40','--timeout','120','--jobs','2',
             '--fast','python3 oracle/replay.py fast '+name,
             '--run','python3 oracle/replay.py replay '+name,'--out',output]
        result=subprocess.run(cmd)
        if result.returncode not in (0,1) or not output.is_file():
            raise RuntimeError(cmd)
        batch=read(output)
        assert result.returncode==int(any(r['result']=='SURVIVED' for r in batch)),name
        assert not any(r['result']=='timeout' for r in batch),name
    assert signatures(work)==sig,'inputs changed during sweep'
    ledger=work/table.name
    with ledger.open('w') as stream:
        writer=csv.DictWriter(stream,fields,delimiter='\t',lineterminator='\n',
                              quoting=csv.QUOTE_NONE,quotechar=None)
        writer.writeheader()
        for name in names:
            rows=read(work/(name+'.tsv')) if name in changed else rows_for(saved,name)
            check_rows(name,rows)
            writer.writerows(rows)
    sig['ledger']=digest(ledger.read_bytes())
    (work/manifest.name).write_text(json.dumps(sig,indent=2,sort_keys=True)+'\n')
    print('Renewed',len(changed),'modules in',work)

if __name__=='__main__':
    target=Path(os.environ['CARGO_TARGET_DIR'])/'ash-tmp'
    target.mkdir(parents=True,exist_ok=True)
    os.environ['TMPDIR']=str(target.resolve())
    tempfile.tempdir=None
    work=Path(tempfile.mkdtemp(dir=os.environ['TMPDIR']))
    print('Sweep scratch',work,flush=True)
    renew(work)
