"""Reuse unchanged samples by source, vector and test digest. A new
compiler alone does not invalidate a mutation run (COMPILER, update 6).
"""
import csv,hashlib,json,os,shlex,subprocess
from pathlib import Path

def fingerprint(file,pin):
    # The runner's reporting changed at update 7. Hash actual replay inputs,
    # including all vendored files and the pin that ran this sample.
    stem=file.stem
    check=Path('oracle/check.py').read_text()
    parts=[pin.encode(),file.read_bytes(),Path('order').read_bytes()]
    paths=sorted(p for p in Path('vendor').rglob('*') if p.is_file() and p.name!='snapshot')
    if stem=='live_reader':
        paths.extend(['oracle/prepare.tsv','oracle/parse.tsv'])
        parts.append(check[check.index('def replay('):check.index('def native(')].encode())
    else:
        import vectors
        paths.append('oracle/providers.sha256')
        if stem=='writer':
            parts.append(vectors.statements().encode())
        elif stem=='control':
            paths.append('oracle/control.lsrk')
        elif stem=='active_store':
            paths.extend(['state/active_fields.lsrk','oracle/store.lsrk'])
        elif stem=='reply_store':
            paths.extend(['state/reply_fields.lsrk','oracle/replies.lsrk'])
        else:
            # Build and runtime have separate oracle transcripts. Keep their
            # tests independent of the page, walk, effect and stream samples.
            blocks=Path('oracle/ownership.lsrk').read_text().split('pub fn test_web_active_')[1:]
            for block in blocks:
                if block.startswith('build_') and stem!='build': continue
                if block.startswith('runtime_') and stem not in ('auth','runtime','templates'): continue
                parts.append(block.encode())
            paths.extend(['oracle/web.tsv','oracle/walks.tsv','oracle/build.tsv'])
            parts.append(Path('oracle/vectors.py').read_bytes().split(b'def statements(')[0].rstrip())
            parts.append(check[check.index('def lit('):check.index('def native(')].encode())
            if stem in ('auth','runtime'):
                paths.extend(['oracle/auth-cases.jsonl','oracle/auth_guard.py','oracle/resolve.lsrk'])
            if stem=='build':
                paths.extend(['oracle/build-errors.tsv','oracle/build_cases.py'])
            if stem=='live_replies':
                paths.extend(['oracle/replies.lsrk','state/reply_fields.lsrk','reply_store.lsrk'])
    for p in paths:
        parts.extend([str(p).encode(),Path(p).read_bytes()])
    return hashlib.sha256(b'\0'.join(parts)).hexdigest()

def entry(file, entries, command, pin):
    return dict(file=file.name,compiler_pin=pin,command=command,inputs=fingerprint(file,pin),
                sampled=hashlib.sha256(json.dumps(entries,sort_keys=True).encode()).hexdigest(),
                tried=len(entries),refused=sum(x['result']=='refused' for x in entries))

def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))

def explained(row):
    if row['result']=='refused': return True
    if row['result']!='SURVIVED': return False
    return any(all(reason[k]==row[k] for k in ('file','line','was','became')) and reason['reason']
               for reason in read(Path('mutation-survivors.tsv')))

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
            if (entry(file,entries,previous['command'],previous['compiler_pin'])=={k:v for k,v in previous.items() if k!='original_inputs'}
                and all(map(explained,entries)) and previous['tried']==(0 if name=='templates' else 8)):
                print('unchanged mutation sample',file,previous['compiler_pin'],flush=True)
                result.append(previous)
                rows.extend(entries)
                continue
        log=D/(name+'.tsv')
        command=['kmutate',str(file),'--root','.','--max','8','--seed','1',
                 '--run',check+('test' if name=='live_reader' else 'mutation'),'--out',str(log)]
        log.unlink(missing_ok=True)
        status=subprocess.run(command,env=env)
        entries=read(log)
        if status.returncode and not (status.returncode==1 and any(r['result']=='SURVIVED' for r in entries) and all(map(explained,entries))):
            status.check_returncode()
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
    assert all(map(explained,rows))
