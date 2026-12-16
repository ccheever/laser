"""Supplement the original sweep for the two edited implementations only."""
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

FILES={'store/schema_owner.lsrk':'python3 -B store/oracle/schema.py',
       'store/state.lsrk':'python3 -B oracle/mutation.py store/state.lsrk'}


def inputs(here,pin):
    root=here.parent
    h=hashlib.sha256(pin.encode())
    paths=set()
    for pattern in ('**/*.lsrk','vendor/**/*','**/oracle/*.csv','**/oracle/*.txt',
                    'oracle/**/*.py','store/oracle/schema_session.rs','store/oracle/schema.py',
                    'store/oracle/sweep.py','store/oracle/contracts.*','store/mutation-survivors.tsv'):
        paths.update(p for p in root.glob(pattern) if p.is_file())
    for p in sorted(paths):
        h.update(str(p.relative_to(root)).encode()+b'\0'+hashlib.sha256(p.read_bytes()).digest())
    return h.hexdigest()


def args(file,log):
    command=FILES[file]
    if (Path(os.environ['LANE_ROOT'])/'lane-env.sh').is_file():
        command='source "$LANE_ROOT/lane-env.sh" && '+command
    return ['kmutate',file,'--root','.', '--run',command,'--max','40','--jobs','1',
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
    report=dict(compiler_pin=pin,inputs_sha256=key,contracts=abi,files=files,
                totals={k:sum(v[k] for v in files.values()) for k in ('seeded','refused')})
    (here/'seam-mutations.json').write_text(json.dumps(report,indent=2)+'\n')
    print(report['totals'],flush=True)
    return report


def check(here,scratch,pin,refresh=False):
    key=inputs(here,pin)
    schema.probe(scratch/'schema_check')
    abi=contracts.check(here,scratch)
    path=here/'seam-mutations.json'
    if not refresh and path.exists():
        saved=json.loads(path.read_text())
        if key==saved['inputs_sha256'] and abi['rejected']==saved['contracts']['rejected']:
            print('Matched store seam mutation sweep',key,flush=True)
            return saved
    def one(file):
        with tempfile.TemporaryDirectory(dir=scratch) as tmp:
            log=Path(tmp)/'sample.tsv'
            proc=subprocess.run(args(file,log),cwd=here.parent,env=dict(os.environ,TMPDIR=tmp))
            assert proc.returncode in (0,1) and log.exists(), (file,proc.returncode)
            return parse(here,file,log)
    with ThreadPoolExecutor(max_workers=2) as pool:
        files=dict(zip(FILES,pool.map(one,FILES)))
    return publish(here,pin,key,abi,files)
