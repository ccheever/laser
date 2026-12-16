"""Supplement the original sweep for the edited implementations only."""
from concurrent.futures import ThreadPoolExecutor
import csv
import hashlib
import json
import os
from pathlib import Path
import shlex
import subprocess
import tempfile

import contracts
import schema
import history

FILES={'store/history_owner.lsrk':'python3 -B store/oracle/history.py',
       'store/schema_owner.lsrk':'python3 -B store/oracle/schema.py',
       'store/state.lsrk':'python3 -B oracle/mutation.py store/state.lsrk'}


def fingerprint(here,pin,file):
    root=here.parent
    paths={root/file,root/'shared/groups/fields.lsrk'}
    if file=='store/history_owner.lsrk':
        paths.update([root/'types.lsrk',root/'base/page/table.lsrk',here/'column.lsrk',here/'change.lsrk',
            here/'oracle/history.py',here/'oracle/history_fast.lsrk',here/'oracle/history_session.rs',
            here/'oracle/owner_fast.py',here/'oracle/schema.py'])
    elif file=='store/schema_owner.lsrk':
        paths.update([root/'shared/listed.lsrk',here/'bind.lsrk',here/'oracle/schema.py',
                      here/'oracle/schema_session.rs',here/'oracle/owner_fast.py',here/'oracle/schema_fast.lsrk'])
    else:
        paths.update(root.glob('vendor/**/*'))
        paths.update(root.glob('oracle/**/*.py'))
        paths.update([root/'types.lsrk',here/'oracle/replay.lsrk',here/'oracle/vectors.csv'])
        for name,directory in [('sources',here),('imports',root)]:
            index=here/'oracle'/(name+'.txt')
            paths.add(index)
            paths.update(directory/v for v in index.read_text().splitlines())
    return dict(pin=pin, files={str(p.relative_to(root)):hashlib.sha256(p.read_bytes()).hexdigest()
                                for p in sorted(paths) if p.is_file()})


def inputs(here,pin):
    data={file:fingerprint(here,pin,file) for file in FILES}
    return hashlib.sha256(json.dumps(data,sort_keys=True).encode()).hexdigest()


def args(file,log):
    command=FILES[file]
    stage='owner_fast.py' if file.endswith('_owner.lsrk') else 'fast.py'
    fast='python3 -B store/oracle/'+stage+' '+file
    if file=='store/history_owner.lsrk':
        fast=command+' fast'
    if (Path(os.environ['LANE_ROOT'])/'lane-env.sh').is_file():
        fast='source "$LANE_ROOT/lane-env.sh" && '+fast
        command='source "$LANE_ROOT/lane-env.sh" && '+command
    return ['kmutate',file,'--root','.', '--fast',fast,'--run',command,'--max','40','--jobs','1',
            '--seed','1','--timeout','120','--out',str(log)]


def parse(here,file,log):
    with (here/'mutation-survivors.tsv').open() as stream:
        known={tuple(row[:4]) for row in list(csv.reader(stream,delimiter='\t'))[1:] if row[4]}
    with log.open() as stream:
        rows=list(csv.DictReader(stream,delimiter='\t'))
    source=(here.parent/file).read_text().splitlines()
    assert rows
    results=[]
    for row in rows:
        pair=tuple(row[k] for k in ('file','line','was','became'))
        assert pair[0]==file and row['source']==source[int(pair[1])-1].strip(), row
        verdict=row['result']
        if verdict=='SURVIVED':
            assert pair in known, row
            verdict='equivalent'
        assert verdict in ('refused','equivalent'), row
        results.append([*pair[1:],verdict])
    return dict(command=shlex.join(args(file,log)).replace(str(log),'$OUT'), seeded=len(rows),
                refused=sum(r[-1]=='refused' for r in results), samples=results)


def publish(here,pin,key,abi,files):
    assert set(files)==FILES.keys() and key==inputs(here,pin)
    for file, sample in files.items():
        sample['inputs']=fingerprint(here,pin,file)
        if 'oracle/fast.py' in sample['command']:
            sample['fast_sha256']=hashlib.sha256((here/'oracle/fast.py').read_bytes()).hexdigest()
    report=dict(compiler_pin=pin,inputs_sha256=key,contracts=abi,files=files,
                totals={k:sum(v[k] for v in files.values()) for k in ('seeded','refused')})
    (here/'seam-mutations.json').write_text(json.dumps(report,indent=2)+'\n')
    print(report['totals'],flush=True)
    return report


def check(here,scratch,pin,refresh=False):
    key=inputs(here,pin)
    schema.probe(scratch/'schema_check')
    abi=contracts.check(here,scratch)
    abi['history']=history.probe(scratch/'history_check')
    path=here/'seam-mutations.json'
    previous={}
    if not refresh and path.exists():
        saved=json.loads(path.read_text())
        previous=saved['files']
        # The previous state-only command used oracle/mutation.py, which
        # never read the separate schema owner builder. Drop its extra key.
        state=previous.get('store/state.lsrk')
        if state and 'oracle/mutation.py store/state.lsrk' in state['command'] and '--fast' not in state['command']:
            state['inputs']['files'].pop('store/oracle/schema.py',None)
        fast_hash=hashlib.sha256((here/'oracle/fast.py').read_bytes()).hexdigest()
        previous={k:v for k,v in previous.items() if v.get('fast_sha256',fast_hash)==fast_hash}
        if set(previous)==FILES.keys() and key==saved['inputs_sha256'] and abi==saved['contracts']:
            print('Matched store seam mutation sweep',key,flush=True)
            return saved
    def one(file):
        old=previous.get(file)
        if old and old.get('inputs')==fingerprint(here,pin,file):
            return old
        with tempfile.TemporaryDirectory(dir=scratch) as tmp:
            log=Path(tmp)/'sample.tsv'
            command=args(file,log)
            # An unavailable tool, bad fixture or broken control must never
            # count as a rejected mutation.
            for flag in ['--fast','--run']:
                subprocess.run(['bash','-c',command[command.index(flag)+1]],cwd=here.parent,
                               env=dict(os.environ,TMPDIR=tmp),check=True)
            proc=subprocess.run(command,cwd=here.parent,env=dict(os.environ,TMPDIR=tmp))
            assert proc.returncode in (0,1) and log.exists(), (file,proc.returncode)
            (scratch/(Path(file).stem+'-current.tsv')).write_bytes(log.read_bytes())
            return parse(here,file,log)
    with ThreadPoolExecutor(max_workers=2) as pool:
        files=dict(zip(FILES,pool.map(one,FILES)))
    return publish(here,pin,key,abi,files)
