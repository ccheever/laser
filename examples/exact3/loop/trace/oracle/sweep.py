import csv, hashlib, json, subprocess, os, sys
from pathlib import Path

def inputs():
    paths=list(Path('vendor/base').glob('*.lsrk'))+list(Path('.').glob('*.lsrk'))
    paths+=[Path(name) for name in ['order','../types.lsrk','../units/catalog.lsrk','../shared/unit_catalog.lsrk']]
    paths+=[Path('oracle',name) for name in ['codec.py','replay.py','scenarios.py','wasm.js','contracts.lsrk','private.lsrk','messages.jsonl','parse.jsonl','audit.jsonl','capture.json']]
    return {str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in paths}

def sweep():
    d=Path("oracle/sweep")
    d.mkdir(exist_ok=True)
    for path in Path('order').read_text().splitlines():
        if '/' in path: continue
        dest=d/(Path(path).stem+'.tsv')
        record=dest.with_suffix('.json')
        fingerprint=inputs()
        args=['kmutate',path,'--root','.','--max','40','--jobs','2','--timeout','40','--run','python3 -B oracle/replay.py fault','--out',str(dest)]
        config=dict(inputs=fingerprint,pin=os.environ['K_PIN'],command=args)
        if record.is_file() and json.loads(record.read_text())==config:continue
        proc=subprocess.run(args,env=dict(os.environ,TRACE_PARENT=str(Path('..').resolve())))
        if proc.returncode not in (0,1):proc.check_returncode()
        assert fingerprint==inputs()
        assert dest.exists() and len(dest.read_text().splitlines())>1
        record.write_text(json.dumps(config,indent=2)+'\n')

def verify():
    rows=[]
    commands=[]
    for path in Path('order').read_text().splitlines():
        if '/' in path: continue
        table=Path("oracle/sweep",Path(path).stem+'.tsv')
        record=json.loads(table.with_suffix('.json').read_text())
        assert record['inputs']==inputs() and record['pin']==os.environ['K_PIN'],path
        commands.append(record['command'])
        assert len(table.read_text().splitlines())==41
        with table.open() as f:
            for r in csv.DictReader(f,delimiter='\t'):
                assert r['file']==path and r['result'] in ('refused','SURVIVED')
                assert Path(path).read_text().splitlines()[int(r['line'])-1].strip().startswith(r['source'])
                rows.append(r)
    with open('mutation-survivors.tsv') as f:
        reasons=list(csv.DictReader(f,delimiter='\t'))
    def key(r):return tuple(r[k] for k in ('file','line','was','became'))
    survived=[key(r) for r in rows if r['result']=='SURVIVED']
    assert survived==[key(r) for r in reasons if r['reason'].strip()],survived
    return dict(commands=commands,seeded=len(rows),refused=len(rows)-len(survived),explained=len(survived))

if __name__=='__main__':sweep()
