from pathlib import Path
import json,shutil,subprocess

def harvest(rust,work,run,mode):
    state=work/'state'
    state.mkdir(exist_ok=True)
    for name in ['index.rs','readers.rs']:
        shutil.copy(rust/'engine/core-plan/src/state/rows'/name,state)
    shutil.copy('oracle/maps.rs',work)
    cmd='cargo build --offline --locked --message-format=json -p exact-core-plan'.split()
    output=subprocess.check_output(cmd,cwd=rust,text=True)
    deps=set()
    extern={}
    for line in output.splitlines():
        obj=json.loads(line)
        if obj['reason']=='compiler-artifact':
            for file in obj['filenames']:
                if file.endswith(('.rlib','.so','.dylib')):
                    deps.add(str(Path(file).parent))
                    name=obj['target']['name']
                    if name in ['exact_core','exact_core_plan']:extern[name]=file
    assert len(extern)==2
    run(2,'rustc','--edition=2021','maps.rs',*['-Ldependency='+p for p in sorted(deps)],*[f'--extern={k}={v}' for k,v in extern.items()])
    output=run(2,'./maps')
    path=Path('oracle/maps.tsv')
    if mode=='harvest':path.write_text(output)
    assert output==path.read_text()
    return len(output.splitlines())

def suite(literal):
    import struct
    data=bytearray()
    for line in Path('oracle/maps.tsv').read_text().splitlines():
        cell,key,value,pos,length,cells,ids=map(json.loads,line.split('\t'))
        packed=[b for a in ids for b in [len(a),*a]]
        data.extend(struct.pack('<QQQIBBBBB',cell,value,pos,length,len(ids),len(key),8*len(cells),len(packed),int(key in ids)))
        data.extend(key)
        for c in cells:data.extend(struct.pack('<Q',c))
        data.extend(packed)
    return (Path('oracle/maps.lsrk').read_text()+'\nconst CP_ROWS_VECTORS: Slice[u8]='+literal(data)+'\n'
            +Path('oracle/map_replay.lsrk').read_text())
