"""Per-file replay receipts. Only changed inputs schedule work."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

group=Path.cwd()
root=group.parent
sys.path.insert(0,str(root/'oracle'))
import standalone
from group import source

oracle=group/'oracle'
node=root/'oracle/schedule/wasm.js'
pin=os.getenv('K_PIN') or os.environ['LASER_PIN']
files=Path('sources.order').read_text().split()
shared=source(group).split(Path(files[0]).read_text())[0]
table=oracle/'kmutate.tsv'
record=oracle/'sweep.json'
columns=['file','line','was','became','result','reason']

# Table names, additional test functions and local dependencies. Queue
# uses only the match predicate from the wait decisions.
plans={
    'registration': ('','test_rc_registration_loan test_rc_subscription_loan',''),
    'waits': ('drain matches','',''),
    'arrival': ('capacity publish','test_rc_asset_overflow test_rc_asset_stride',''),
    'dispatch': ('fixture','test_rc_cursor test_rc_world_cursor','waits scopes queue'),
    'snapshot': ('snapshot','rc_arrival_check_snapshot',''),
    'scopes': ('scopes','',''),
    'queue': ('queue','test_rc_shelf_loans test_rc_shelf_detached','scopes snapshot matches'),
}
assert set(files)=={name+'.lsrk' for name in plans}

def functions(text):
    return {m[1]:m[0] for m in re.finditer(r'^(?:pub )?fn (\w+)\([^\n]+\n(?:\t[^\n]*\n)+',text,re.M)}

def inputs(name):
    tables,extra,deps=plans[Path(name).stem]
    pre=shared
    for dep in deps.split():
        if dep=='matches':
            pre+=functions(Path('waits.lsrk').read_text())['rc_wait_matches']
        else:
            pre+=re.sub(r'^from .*','',Path(dep+'.lsrk').read_text(),flags=re.M)+'\n'
    tests=extra.split()+['rc_case_'+t for t in tables.split()]
    replay=oracle/'replay.lsrk'
    if name=='registration.lsrk':
        replay=standalone.tests
        pre=standalone.shared+pre
    funcs=functions(replay.read_text())
    code=''.join(funcs[t] for t in tests)
    vectors=''.join(line+'\n' for line in (oracle/'vectors.txt').read_text().splitlines()
                    if line.split()[0] in tables.split())
    h=hashlib.sha256()
    for blob in [pin.encode(),pre.encode(),Path(name).read_bytes(),code.encode(),vectors.encode(),
                 node.read_bytes(),Path(__file__).read_bytes(),(root/'oracle/group.py').read_bytes(),
                 *((root/'vendor/game/data'/f).read_bytes() for f in ('text.lsrk','types.lsrk','index.lsrk'))]:
        h.update(hashlib.sha256(blob).digest())
    if name=='registration.lsrk':
        h.update(standalone.tests.read_bytes())
        h.update(Path(standalone.__file__).read_bytes())
    return h.hexdigest(),pre,code,tables.split()

def run(name,trial,work):
    digest,pre,code,tables=inputs(name)
    unit=(trial/'unit.lsrk').read_text()
    test=(trial/'tests.lsrk').read_text()
    assert unit==standalone.source(group) and test.startswith(unit)
    suffix=functions(test[len(unit):])
    for t in tables:
        code+=suffix['rc_replay_'+t]
        literals=[body for fn,body in suffix.items() if fn.startswith('test_rc_'+t+'_')]
        assert literals
        code+=''.join(literals)
    src=work/Path(name).stem
    src.mkdir()
    (src/'prefix').write_text(pre)
    (src/'suffix').write_text(code)
    shutil.copy(node,src/'wasm.js')
    shutil.copy(name,src/name)
    (src/'probe.sh').write_text('''if [ -n "${LANE_ROOT:-}" ]; then source "$LANE_ROOT/lane-env.sh"; fi
set -eu
{ cat prefix; sed '/^from /d' '''+name+'''; echo; cat suffix; } > probe.lsrk
"$LASER" build probe.lsrk --release --lean --target=wasm32 -o tests.wasm
node wasm.js
if [ "$1" = native ]; then "$LASER" test probe.lsrk --native-timeout-ms 3600000; fi
''')
    dest=work/(name+'.tsv')
    result=subprocess.run(['kmutate',src/name,'--root',src,'--jobs','2','--max','40','--timeout','60',
        '--out',dest,'--fast','bash probe.sh fast','--run','bash probe.sh native'],cwd=work)
    assert dest.exists(),result
    rows=read(dest)
    for row in rows:
        assert row['result'] in ('refused','SURVIVED'),row
        row['file']='arrival/'+row['file']
    assert rows and len(rows)<=40
    return rows

def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))

def main():
    receipt=json.loads(record.read_text())
    assert receipt['table']==hashlib.sha256(table.read_bytes()).hexdigest()
    before=read(table)
    current={}
    edited=[]
    rows=[]
    work=None
    for name in files:
        key=inputs(name)[0]
        info=receipt['files'].get(name,{})
        if info.get('inputs')==key and info['compiler']==pin:
            batch=[r for r in before if r['file']=='arrival/'+name]
        else:
            assert len(sys.argv)==2, 'Repeat ./check.sh sweep for '+name
            if work is None:
                work=Path(tempfile.mkdtemp(prefix='sweep.',dir=os.environ['CARGO_TARGET_DIR']))
                print('Mutation logs in',work,flush=True)
            edited.append(name)
            batch=run(name,Path(sys.argv[1]),work)
            info=dict(inputs=key,compiler=pin,seeded=len(batch),refused=sum(r['result']=='refused' for r in batch))
        assert len(batch)==info['seeded'] and batch
        assert sum(r['result']=='refused' for r in batch)==info['refused']
        current[name]=info
        rows.extend(batch)

    def key(row):
        return tuple(row[c] for c in columns[:-1])
    known={key(r):r['reason'] for r in read(group/'mutation-survivors.tsv')}
    missing=[]
    for r in rows:
        reason='-'
        if r['result']=='SURVIVED':
            reason=known.pop(key(r),None)
            if not reason or reason=='-':
                missing.append(key(r))
        if r['file'].split('/')[-1] not in edited:
            assert r['reason']==reason,r
        r['reason']=reason
    assert not missing and not known,(missing,known)
    if edited:
        with table.open('w') as f:
            out=csv.DictWriter(f,fieldnames=columns,extrasaction='ignore',lineterminator='\n',delimiter='\t')
            out.writeheader()
            out.writerows(rows)
    latest=dict(files=current,table=hashlib.sha256(table.read_bytes()).hexdigest(),compiler=pin,
                command='./check.sh sweep',seeded=len(rows),refused=sum(r['result']=='refused' for r in rows))
    if edited:
        record.write_text(json.dumps(latest,indent=2)+'\n')
    else:
        assert latest==receipt
    print('Validated',latest['refused'],'of',len(rows),'refused. Swept',edited)

if __name__=='__main__':
    main()
