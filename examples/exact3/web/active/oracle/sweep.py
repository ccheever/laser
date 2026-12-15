"""Reuse unchanged samples by source, vector and test digest. A new
compiler alone does not invalidate a mutation run (COMPILER, update 6).
"""
import csv,hashlib,json,os,shlex,subprocess
from pathlib import Path

def fingerprint(file):
    stem=file.stem
    check=Path('oracle/check.py').read_text()
    parts=[file.read_bytes(),check[check.index('def test('):check.index('def benchmark(')].encode()]
    if stem=='live_reader':
        paths=['oracle/prepare.tsv','oracle/parse.tsv']
        parts.append(check[check.index('def replay('):check.index('def native(')].encode())
    else:
        import vectors
        base=['oracle/ownership.lsrk','oracle/build.tsv','oracle/web.tsv','oracle/walks.tsv']
        paths={
            'control':['oracle/control.lsrk'],
            'active_store':['state/active_fields.lsrk','oracle/store.lsrk'],
            'reply_store':['state/reply_fields.lsrk','oracle/replies.lsrk'],
            'live_replies':base+['oracle/replies.lsrk','state/reply_fields.lsrk','reply_store.lsrk'],
            'writer':[],
        }.get(stem,base)
        if stem=='writer':
            parts.append(vectors.statements().encode())
        if 'oracle/web.tsv' in paths:
            parts.append(Path('oracle/vectors.py').read_bytes().split(b'def statements(')[0].rstrip())
            parts.append(check[check.index('def lit('):check.index('def native(')].encode())
    parts.extend(Path(p).read_bytes() for p in paths)
    return hashlib.sha256(b'\0'.join(parts)).hexdigest()

def entry(file, entries, command, pin):
    return dict(file=file.name,compiler_pin=pin,command=command,inputs=fingerprint(file),
                sampled=hashlib.sha256(json.dumps(entries,sort_keys=True).encode()).hexdigest(),
                tried=len(entries),refused=sum(x['result']=='refused' for x in entries))

def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))

def sweep(D):
    rows=[]
    env=dict(os.environ,WEB_SIBLINGS=str(Path('..').resolve()),CARGO_TARGET_DIR=str(D/'mutation-target'))
    check='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; export CARGO_TARGET_DIR="$ACTIVE_MUTATION_TARGET"; ./check.sh '
    env['ACTIVE_MUTATION_TARGET']=env['CARGO_TARGET_DIR']
    result=[]
    receipts=Path('sweep.json')
    old={r['file']:r for r in json.loads(receipts.read_text()) if 'file' in r} if receipts.exists() else {}
    recorded=read(Path('sweep.tsv')) if Path('sweep.tsv').exists() else []
    for file in sorted(Path('.').glob('*.lsrk')):
        name=file.stem
        previous=old.get(file.name)
        if previous:
            entries=[r for r in recorded if r['file']==file.name]
            if (entry(file,entries,previous['command'],previous['compiler_pin'])==previous
                and previous['tried']==previous['refused']==(0 if name=='templates' else 8)):
                print('unchanged mutation sample',file,previous['compiler_pin'],flush=True)
                result.append(previous)
                rows.extend(entries)
                continue
        log=D/(name+'.tsv')
        command=['kmutate',str(file),'--root','.','--max','8','--seed','1',
                 '--run',check+('test' if name=='live_reader' else 'mutation'),'--out',str(log)]
        subprocess.run(command,env=env,check=True)
        entries=read(log)
        result.append(entry(file,entries,shlex.join(command).replace(str(D),'$TMPDIR'),env['K_PIN']))
        rows.extend(entries)
    save(rows)
    receipts.write_text(json.dumps(result,indent=2)+'\n')
    return result
def save(rows):
    files={p.name for p in Path('.').glob('*.lsrk') if p.name!='templates.lsrk'}
    assert {r['file'] for r in rows}==files
    assert all(sum(r['file']==f for r in rows)==8 for f in files)
    with open('sweep.tsv','w') as f:
        w=csv.DictWriter(f,delimiter='\t',fieldnames=rows[0].keys(),lineterminator='\n')
        w.writeheader()
        w.writerows(rows)
    assert all(r['result']=='refused' for r in rows)
