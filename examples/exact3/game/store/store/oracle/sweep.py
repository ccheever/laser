"""Independent sampled kmutate sweep in copies of the whole crate."""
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


def inputs(here, pin):
    root=here.parent
    h=hashlib.sha256(pin.encode())
    paths=set()
    for pattern in ('**/*.lsrk','vendor/**/*','**/oracle/*.csv','**/oracle/*.txt',
                    'oracle/**/*.py','store/oracle/*.rs','store/oracle/bytecheck.py',
                    'store/oracle/sweep.py','store/oracle/contracts.py','store/mutation-survivors.tsv'):
        paths.update(p for p in root.glob(pattern) if p.is_file())
    for p in sorted(paths):
        h.update(str(p.relative_to(root)).encode()+b'\0'+hashlib.sha256(p.read_bytes()).digest())
    return h.hexdigest()


def check(here, scratch, pin, refresh=False):
    path=here/'mutation-results.json'
    key=inputs(here,pin)
    abi=contracts.check(here,scratch)
    if not refresh and path.exists():
        saved=json.loads(path.read_text())
        if key==saved['inputs_sha256'] and abi['rejected']==saved['contracts']['rejected']:
            print('Matched independent mutation sweep',key,flush=True)
            return saved
    with (here/'mutation-survivors.tsv').open() as stream:
        known={tuple(row[:4]) for row in list(csv.reader(stream,delimiter='\t'))[1:] if row[4]}
    files=sorted(p.relative_to(here.parent).as_posix() for p in here.glob('*.lsrk'))
    def one(file):
        command='python3 -B oracle/mutation.py '+file
        if file=='store/bytes_owner.lsrk':
            command='python3 -B store/oracle/bytecheck.py mutant'
        if (Path(os.environ['LANE_ROOT'])/'lane-env.sh').is_file():
            command='source "$LANE_ROOT/lane-env.sh" && '+command
        with tempfile.TemporaryDirectory(dir=scratch) as tmp:
            log=Path(tmp)/'sample.tsv'
            args=['kmutate',file,'--root','.', '--run',command,'--max','40','--jobs','1',
                  '--seed','1','--timeout','120','--out',str(log)]
            proc=subprocess.run(args,cwd=here.parent,env=dict(os.environ,TMPDIR=tmp))
            assert proc.returncode in (0,1) and log.exists(), (file,proc.returncode)
            with log.open() as f:
                rows=list(csv.DictReader(f, delimiter='\t'))
            assert rows
            results=[]
            for row in rows:
                pair=tuple(row[k] for k in ('file','line','was','became'))
                assert pair[0]==file
                verdict=row['result']
                if verdict=='SURVIVED':
                    fault=(Path(file).stem,int(pair[1]),pair[2],pair[3])
                    if any((n,line)==fault[:2] and old.count(pair[2])==1 and
                           old.replace(pair[2],pair[3])==new for n,line,old,new in contracts.edits):
                        assert fault[0]+':'+pair[1] in abi['rejected']
                        verdict='contract refused'
                    else:
                        assert pair in known, row
                        verdict='equivalent'
                assert verdict in ('refused','contract refused','equivalent'), row
                results.append([*pair[1:],verdict])
        result=dict(command=shlex.join(args).replace(str(log),'$OUT'),seeded=len(rows),samples=results)
        for name in ('refused','contract refused','equivalent'):
            result[name]=sum(r[-1]==name for r in results)
        return result
    with ThreadPoolExecutor(max_workers=3) as pool:
        files=dict(zip(files,pool.map(one,files)))
    assert key==inputs(here,pin)
    report=dict(compiler_pin=pin,inputs_sha256=key,contracts=abi,files=files,
                totals={k:sum(v[k] for v in files.values()) for k in
                        ('seeded','refused','contract refused','equivalent')})
    path.write_text(json.dumps(report,indent=2)+'\n')
    print(report['totals'],flush=True)
    return report
