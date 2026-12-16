"""Only the new modules need a sweep. Keep the original hashes reproducible."""
from pathlib import Path
import csv, hashlib, json, os, subprocess, tempfile

groups={'keybytes':['names','walk','retention','keybytes'],
        'symbols':['symbols'],'session':['checker','symbols','session']}

def stage(group,target):
    inputs=groups[group]
    for module in inputs:
        (target/(module+'.lsrk')).write_bytes(Path(module+'.lsrk').read_bytes())
    (target/'watch_fields.lsrk').write_bytes(Path('watch_fields.lsrk').read_bytes())
    for lib in ['text','table','digest']:
        (target/(lib+'.lsrk')).write_bytes(Path('vendor/base',lib+'.lsrk').read_bytes())
    (target/'shared.lsrk').write_bytes(Path('../shared/shared.lsrk').read_bytes())
    if group=='keybytes':
        (target/'debug_data.lsrk').write_bytes(Path('vendor/style/debug_data.lsrk').read_bytes())
        names=target/'names.lsrk'
        names.write_text(names.read_text().replace('CliWalk, CliBase','CliWalk'))
        inputs=['debug_data']+inputs
    if group!='keybytes':
        (target/'imports.txt').write_text('from "text.lsrk" import base_validate\n')
    flags=' --json --native-timeout-ms 3600000'
    files=' '.join(m+'.lsrk' for m in inputs)
    for suffix in ('','_extra'):
        name=group+suffix+'.lsrk'
        (target/('replay'+suffix+'.txt')).write_bytes(Path('oracle',name).read_bytes())
    prefix='cat '+('imports.txt ' if group!='keybytes' else '')+files+' replay.txt'
    runner=' | awk \'/^from / {print;next} {a[++n]=$0} END{for(i=1;i<=n;i++)print a[i]}\' > trial.lsrk && "$LASER" test trial.lsrk'+flags
    return prefix+runner,prefix+' replay_extra.txt'+runner

def sweep(group):
    out=Path('oracle/sweeps',group+'.tsv')
    cache=out.with_suffix('.json')
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        target=Path(tmp)
        fast,full=stage(group,target)
        h=hashlib.sha256(Path(__file__).read_bytes())
        h.update((fast+full+os.environ['K_PIN']).encode())
        for p in sorted(target.iterdir()):h.update(p.name.encode()+p.read_bytes())
        key=h.hexdigest()
        if not (out.exists() and cache.exists() and json.loads(cache.read_text())==[key,hashlib.sha256(out.read_bytes()).hexdigest()]):
            temp=target.parent/(target.name+'.tsv')
            args=['kmutate',group+'.lsrk','--root',str(target),'--max','40','--jobs',str(min(2,int(os.getenv('FW_JOBS','2')))),
                  '--fast',fast,'--run',full,'--out',str(temp)]
            code=subprocess.run(args,cwd=target).returncode
            if code not in [0,1] or not temp.exists():raise RuntimeError(args)
            temp.replace(out)
            cache.write_text(json.dumps([key,hashlib.sha256(out.read_bytes()).hexdigest()])+'\n')
    rows=list(csv.DictReader(out.open(),delimiter='\t'))
    assert rows and all(r['result'].lower() in ['refused','survived'] for r in rows)
    return dict(group=group,hash=key,fast=fast,command=full,seeded=len(rows),refused=sum(r['result']=='refused' for r in rows))

if __name__=='__main__':
    import sys
    for g in sys.argv[1:]:print(sweep(g),flush=True)
