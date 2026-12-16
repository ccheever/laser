"""Content checks for providers, replay dependencies and per-file faults."""
import csv,hashlib,json,os,subprocess
from pathlib import Path
import check

def sha(b): return hashlib.sha256(b).hexdigest()

def snapshots():
    root=Path(os.environ.get("AT_BASE_SNAPSHOTS","../../../base/snapshot"))
    latest=max(d for d in root.iterdir() if d.name.isdigit())
    files={}
    for folder in (Path('../vendor/base'),Path('vendor/base')):
        for path in sorted(folder.glob('*.lsrk')):
            assert path.read_bytes()==(latest/path.name).read_bytes(),path
            print(path,'equals base',latest.name,flush=True)
            files[str(path)]=sha(path.read_bytes())
    assert files
    return dict(snapshot=latest.name,files=files)

def unicode_table():
    check.run('rustc','--edition=2021','-O',check.root/'oracle/escapes.rs','-o','escapes')
    table=check.run('./escapes')
    assert 'b"'+table+'"' in Path('diagnostic.lsrk').read_text()
    return sha(table.encode())

def digest(paths):
    return sha(json.dumps({str(p):sha(Path(p).read_bytes()) for p in paths},sort_keys=True).encode())

def inputs(w,compiler):
    import fixed
    source=Path('order').read_text().splitlines()+['oracle/stages.lsrk']
    current={p:sha(Path(p).read_bytes()) for p in source}
    rows=list(csv.DictReader(Path('oracle/mutations.tsv').open(),delimiter='\t'))
    deps=['../types.lsrk','../shared/building.lsrk','../selection/registry.lsrk','../selection/grid.lsrk',
        '../catalogue_inputs/recipe.lsrk','../catalogue_inputs/inputs.lsrk',
        *['../symbols/'+name+'.lsrk' for name in ['names','io','ledger','map']],
        *sorted(Path('../vendor/base').glob('*.lsrk'))]
    graph=json.loads((w/'combined.json').read_text())['order']
    wire=digest([Path('..')/p for p in graph if not p.startswith('prebuilt/')]+['../types.lsrk','../selection/oracle/vectors.jsonl'])
    common=digest(deps)
    extended=digest(['vendor/base/ignore.lsrk','../devices/common.lsrk','../devices/values.lsrk'])
    old=sha(check.probes().encode())
    records={}
    for p in source:
        name=Path(p).stem
        sample=[r for r in rows if r['file']==p]
        assert 0<len(sample)<=40,p
        item=dict(source=current[p],result=sha(json.dumps(sample,sort_keys=True).encode()),faults=len(sample),
                  shared=wire if name=='wire' else common)
        if name in ['metadata','environment','holder','diagnostic']:
            item.update(tests=sha(fixed.replay(name).encode()),vectors=sha(Path('oracle',name+'.jsonl').read_bytes()),
                providers=extended,fast='TMPDIR="$PWD" python3 -B oracle/fixed.py '+name)
        elif name=='wire':
            item.update(tests=digest(['oracle/wire.rs','oracle/rows.tsv','oracle/wire_sweep.py','oracle/combined_check.py']))
        else:
            item.update(tests=old,vectors=digest(['oracle/'+f for f in ['commit.tsv','sdk.tsv','ledger.tsv','pack.jsons',
                'rows.tsv','hooks.tsv','stages.lsrk']]))
        records[p]=item
    scripts=['check','join','fixed','vectors','hooks','pack','sdk','replay','sweep','survey_cases','pins']
    return dict(compiler=compiler,rust=os.environ['EXACT3_PIN'],files=records,
        scripts={str(p):sha(p.read_bytes()) for p in [Path('oracle/'+m+'.py') for m in scripts]+[Path('oracle/wasm.js'),Path('order')]})

def verify(w,pin):
    path=Path('oracle/mutation-pins.json')
    now=inputs(w,pin)
    saved=json.loads(path.read_text())
    for key,value in now.items():
        assert saved.get(key)==value,'mutation inputs changed: '+key+' '+str([k for k in value if saved[key].get(k)!=value[k]] if isinstance(value,dict) else value)
    print('verified mutation samples',len(saved['files']),flush=True)
    return sha(path.read_bytes())
