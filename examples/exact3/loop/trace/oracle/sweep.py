"""Retain per-file results and the original inputs behind historical runs."""
import csv, hashlib, json, subprocess, os, sys
from pathlib import Path

paths=Path('order').read_text().splitlines()+['owner/trace_store.lsrk']
updated={'codec','project','publish','trace_store'}
directory=Path("oracle/sweep")

def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def inputs(name):
    files=['oracle/focus.py','oracle/wasm.js','oracle/replay.py','oracle/codec.py','oracle/scenarios.py','../types.lsrk']
    if name=='trace_store':
        files+=['owner/trace_store.lsrk','oracle/store_test.lsrk']
    else:
        files+=paths[:-1]+['order','../units/catalog.lsrk','../shared/unit_catalog.lsrk','../shared/tree_digest.lsrk','../process/vendor/base/digest.lsrk']
        files+=sorted(map(str,Path('vendor/base').glob('*.lsrk')))
        if name=='codec':
            files+=['oracle/private.lsrk','oracle/contracts.lsrk','oracle/codec_test.lsrk','oracle/parse.jsonl']
        else:
            files+=['oracle/vectors.py','oracle/'+name+'_test.lsrk','oracle/'+('dispatch.jsonl' if name=='publish' else 'capture.json')]
    return {f:digest(f) for f in files}

def config(path):
    name=Path(path).stem
    dest=directory/(name+'.tsv')
    cmd='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/focus.py '+name
    args=['kmutate',path,'--root','.','--max','40','--jobs','2','--timeout','60','--fast',cmd+' fast','--run',cmd+' full','--out',str(dest)]
    return dict(inputs=inputs(name),pin=os.environ['K_PIN'],command=args)

def sweep(only=()):
    for path in paths:
        name=Path(path).stem
        if name not in updated or (only and name not in only): continue
        dest=directory/(name+'.tsv')
        record=dest.with_suffix('.json')
        spec=config(path)
        if record.exists() and json.loads(record.read_text())==spec: continue
        proc=subprocess.run(spec['command'],env=dict(os.environ,TRACE_PARENT=str(Path('..').resolve())))
        if proc.returncode not in (0,1):proc.check_returncode()
        assert spec==config(path)
        assert dest.exists() and len(dest.read_text().splitlines())>1
        record.write_text(json.dumps(spec,indent=2)+'\n')

def verify():
    rows=[]
    commands=[]
    history={}
    for path in paths:
        name=Path(path).stem
        table=directory/(name+'.tsv')
        record=json.loads(table.with_suffix('.json').read_text())
        if name in updated:
            assert record==config(path)
        else:
            # The old invocation ran a larger graph. Keep its provenance
            # as history for unedited files, never as a fresh run of it.
            history[path]=record['pin']
            assert record['pin']==os.environ['K_PIN']
            for f,h in record['inputs'].items():
                if f not in ('order','oracle/replay.py','codec.lsrk'):
                    assert digest(f)==h,(path,f)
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
    return dict(historical=history,commands=commands,seeded=len(rows),refused=len(rows)-len(survived),explained=len(survived))

if __name__=='__main__':sweep(sys.argv[1:])
