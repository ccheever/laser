"""Project each mutation run onto the files read by its replay."""
from hashlib import sha256
from pathlib import Path
import json
import os
import shutil
import subprocess
import sweep

# Modules added after the initial independent suite. No earlier module
# depends on them. List transitive inputs of each replay in build order.
CASES = {
    'issue': (('types.lsrk',), ('issue',)),
    'access': (('types.lsrk', 'shared/payload.lsrk', 'records/records.lsrk', 'producer/sync.lsrk'), ('access',)),
    'loans': (('types.lsrk','producer/rows.lsrk'), ('loans','loan_limits')),
    'uploads': (('types.lsrk',), ('uploads',)),
    'variants': ((), ('variants','variant_limits')),
    'subscriptions': ((), ('subscriptions',)),
}

def run(group,work,staged,refresh):
    folder=staged/'producer'
    order=folder/'sources.order'
    vectors=folder/'oracle/vectors.txt'
    content=order.read_text()
    trace=vectors.read_text()
    replay=folder/'oracle/replay.lsrk'
    tests=replay.read_text()
    tags={tag for _,names in CASES.values() for tag in names}
    assert set(content.split())=={name+'.lsrk' for name in (*sweep.CASES,*CASES)}
    try:
        replay.write_text(tests.split('\n// Additional producer traces')[0])
        order.write_text(''.join(line for line in content.splitlines(True) if Path(line.strip()).stem in sweep.CASES))
        vectors.write_text(''.join(row for row in trace.splitlines(True) if row.split()[0] not in tags))
        # Validate the original nine modules with their unchanged joined
        # dependencies, generated replay, vectors, compiler and tool hashes.
        report=sweep.run(folder,work,staged,False)
    finally:
        order.write_text(content)
        vectors.write_text(trace)
        replay.write_text(tests)
    for stem, (inputs, names) in CASES.items():
        name=stem+'.lsrk'
        scratch=work/stem
        scratch.mkdir()
        shutil.copyfile(group/name,scratch/name)
        (scratch/'before').write_text(''.join(
            line for src in inputs for line in (staged/src).read_text().splitlines(True)
            if not line.startswith('from ')))
        (scratch/'after').write_text('\n'+sweep.suffix(group,names))
        shutil.copyfile(staged/'oracle/schedule/wasm.js',scratch/'wasm.js')
        prepare=f"""(cat before; sed '/^from /d' {name}; cat after) > tests.lsrk"""
        fast=prepare+' && "$LASER" build tests.lsrk --release --lean --target=wasm32 -o tests.wasm && node wasm.js'
        slow=prepare+' && "$LASER" test tests.lsrk --json --native-timeout-ms 3600000'
        key=sha256((fast+slow+os.environ['K_PIN']).encode())
        for p in sorted(scratch.iterdir()):
            key.update(sha256(p.read_bytes()).digest())
        # "after" is the complete executable test and every vector for this module.
        folder=group/'oracle/sweeps'
        log=folder/(name+'.tsv')
        meta=folder/(name+'.json')
        prev=json.loads(meta.read_text()) if meta.exists() else {}
        if prev.get('hash')!=key.hexdigest() or not log.exists() or prev.get('tsv')!=sha256(log.read_bytes()).hexdigest():
            if not refresh: raise ValueError('Run ./check.sh sweep for '+name)
            proc=subprocess.run(['kmutate',name,'--root','.', '--fast',fast,'--run',slow,
                '--jobs','2','--max','40','--out',str(log)],cwd=scratch)
            if proc.returncode and not (proc.returncode==1 and 'SURVIVED' in log.read_text()):
                proc.check_returncode()
            meta.write_text(json.dumps(dict(hash=key.hexdigest(),tsv=sha256(log.read_bytes()).hexdigest(),
                compiler=os.environ['K_PIN'],fast=fast,command=slow),indent=2)+'\n')
        rows=log.read_text().splitlines()[1:]
        assert rows and all(row.split(chr(9))[5] in ('refused','SURVIVED') for row in rows)
        report[name]=dict(tried=len(rows),survived=sum('SURVIVED' in r for r in rows),hash=key.hexdigest())
    return report
