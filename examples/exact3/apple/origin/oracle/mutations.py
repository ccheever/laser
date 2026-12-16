"""Keep the original compiler pin with each unchanged mutation sample."""
import hashlib, json, os
from pathlib import Path
import fifo, focus, seeds

def sha(data):
    return hashlib.sha256(data.encode()).hexdigest()

def focused_hashes(source,replay):
    src=source()
    result={}
    for file in sorted(Path('.').glob('*.lsrk')):
        name=file.stem
        if name=='types': continue  # declarations only
        parts=[file.read_text()]
        if name=='lib': parts.append(Path('vendor/apple/types.lsrk').read_text())
        if name in ('owner','queue'):
            parts.append(Path('types.lsrk').read_text())
            if name=='queue':
                parts.append(fifo.source())
            else:
                parts.extend([Path('queue.lsrk').read_text(),Path('oracle/owner.rs').read_text()])
                parts.extend(r for r in Path('oracle/vectors.txt').read_text().splitlines() if r.startswith('route '))
        else:
            mode={'location':'url','presentation':'view'}.get(name,name)
            focus.focused(mode,src,replay,parts.append)
        result[file.name]=sha('\0'.join(parts))
    return result

def inputs(source,replay):
    # A sweep is reusable only for this compiler, runner and provider tree.
    paths=[Path('check.sh'),*(Path('oracle')/n for n in (
        'mutate.sh','check.py','wasm.js','providers.py','focus.py','fifo.py','replay.py'))]
    paths+=sorted(p for p in Path('vendor').rglob('*') if p.is_file())
    common=sha('\0'.join(str(p)+'\0'+hashlib.sha256(p.read_bytes()).hexdigest() for p in paths))
    return {name:sha('\0'.join((os.environ['K_PIN'],common,digest)))
            for name,digest in focused_hashes(source,replay).items()}

def rows(table):
    header,*lines=table.read_text().splitlines(keepends=True)
    result={}
    for line in lines:
        name=line.split('\t',1)[0]
        result[name]=result.get(name,'')+line
    return header,result

def refresh(source,replay,work,root,run):
    table=Path('mutation-sweep.tsv')
    pins=Path('mutation-pins.json')
    previous=json.loads(pins.read_text())
    header,records=rows(table)
    for name,item in previous.items():
        assert sha(records[name])==item['rows'],name
    current=inputs(source,replay)
    changed=[name for name,digest in current.items() if previous.get(name,{}).get('inputs')!=digest
             or previous[name]['compiler']!=os.environ['K_PIN']]
    tmp=work/'sweep.tsv'
    if changed:
        run([root/'oracle/mutate.sh',tmp,*[Path(name).stem for name in changed]],root,rung=2)
        title,fresh=rows(tmp)
        assert title==header and set(fresh)==set(changed)
        records.update(fresh)
    tmp.write_text(header+''.join(records[name] for name in current))
    report=seeds.sweep(tmp)
    updated={name:dict(inputs=digest,rows=sha(records[name]),
                       compiler=os.environ['K_PIN'] if name in changed else previous[name]['compiler'])
             for name,digest in current.items()}
    table.write_bytes(tmp.read_bytes())
    pins.write_text(json.dumps(updated,indent=2)+'\n')
    report['pins']={n:item['compiler'] for n,item in updated.items()}
    report['reswept']=changed
    return report
