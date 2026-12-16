"""Only a completed, failing replay counts as a refusal. kmutate sees
exit codes alone, so independently verify the receipt of each child."""
import csv, hashlib, json, os, re, subprocess, sys, tempfile, traceback
from pathlib import Path
from render import replay
from stage import assemble

LIMIT=12
FAST='./check.sh mutant fast'
FULL='./check.sh mutant'
OPTIONS=['--fast',FAST,'--run',FULL,'--max',str(LIMIT),'--jobs','2','--timeout','900']

def focused(tests,name):
    # Keep the replay helpers, but execute only tests calling this owner.
    functions=set(re.findall(r'^(?:pub )?fn (ses_origin_\w+)\(',Path(name+'.lsrk').read_text(),re.M))
    if 'ses_origin_pump' in functions:
        functions.add('ses_origin_step')
    def select(match):
        return match[0] if any(fn+'(' in match[0] for fn in functions) else ''
    subset=re.sub(r'^@export_abi\npub fn test_.*(?:\n\t.*)*',select,tests,flags=re.M)
    assert 'pub fn test_' in subset,name
    return subset

def mutant(fast=False):
    env=os.environ
    with tempfile.TemporaryDirectory(dir=env['TMPDIR']) as d:
        w=Path(d)
        tests=replay()
        if fast: tests=focused(tests,env['SES_MUTATION_FILE'])
        (w/'mutant.lsrk').write_text(assemble(w)+tests)
        r=subprocess.run([env['LASER'],'test','mutant.lsrk','--json'],cwd=w,text=True,stdout=subprocess.PIPE)
        result=json.loads(r.stdout)
        assert r.returncode in (0,1) and result['entry_errors']==0 and not result['fuel_exhausted'],result
        assert [(e['path'],e['status']) for e in result['entries']]==[('mutant.lsrk','complete')],result
        cases=result['entries'][0]['tests']
        assert len(cases)==tests.count('pub fn test_')>0
        failed=[t['name'] for t in cases if t['status']=='failed']
        assert all(t['status'] in ('passed','failed') for t in cases)
        assert result['failed']==len(failed) and result['passed']+len(failed)==len(cases)
        assert bool(r.returncode)==bool(failed)==(not result['ok'])
        return failed

def child(fast):
    root=os.getenv('SES_RECEIPTS')
    receipt=None
    if root:
        receipt=Path(root)/(Path.cwd().name+('.fast' if fast else '.full'))
    try:
        failed=mutant(fast)
    except Exception:
        traceback.print_exc()
        if receipt: receipt.write_text(traceback.format_exc()[-3000:])
        return 2
    if receipt: receipt.write_text(json.dumps(failed))
    if failed: print('failed replay',*failed)
    return int(bool(failed))

def verified(receipts,n):
    def read(label):
        path=receipts/label
        raw=path.read_text()
        if not raw.startswith('['): raise RuntimeError(label+' infrastructure failure\n'+raw)
        return json.loads(raw)
    assert read('base.full')==read('base-fast.fast')==[]
    return sum(bool(read(f'm{i}.fast') or read(f'm{i}.full')) for i in range(n))

def sample(work,names):
    env=dict(os.environ,SES_ORIGIN_GROUPS=str(Path(os.getenv('SES_ORIGIN_GROUPS','..')).resolve()))
    for name in names:
        dest=work/(name+'.tsv')
        dest.parent.mkdir(parents=True,exist_ok=True)
        cmd=['kmutate',name+'.lsrk','--root','.',*OPTIONS,'--out',str(dest)]
        dest.unlink(missing_ok=True)
        print(' '.join(cmd),flush=True)
        with tempfile.TemporaryDirectory(dir=work) as tmp:
            env.update(SES_RECEIPTS=tmp,SES_MUTATION_FILE=name)
            r=subprocess.run(cmd,env=env,capture_output=True,text=True)
            (work/(name+'.log')).write_text(r.stdout+r.stderr)
            print(r.returncode,r.stdout[-1400:],r.stderr[-500:],flush=True)
            assert r.returncode in (0,1) and dest.is_file(),name
            rows=trials(dest)
            assert verified(Path(tmp),len(rows))==sum(t['result']=='refused' for t in rows),name

def keys(pin):
    base=hashlib.sha256(pin.encode())
    parent=Path(os.getenv('SES_ORIGIN_GROUPS','..'))
    def add(label,path):
        base.update(label.encode()+b'\0'+path.read_bytes()+b'\0')
    for path in ('types.lsrk','shared/root_choice.lsrk'):
        add(path,parent/path)
    for p in [Path(name) for name in ('check.sh','sources.order','oracle/run.py',
              'oracle/mutations.py','oracle/stage.py','oracle/render.py')]:
        add(str(p),p)
    for p in sorted(Path('vendor').rglob('*')):
        if p.is_file(): add(str(p),p)
    implementations=[*sorted(Path('.').glob('*.lsrk')),Path('oracle/sentences.lsrk')]
    for p in implementations: add(str(p),p)
    tests=replay()
    result={}
    for p in implementations:
        if not re.search(r'^(?:pub )?fn ses_origin_',p.read_text(),re.M): continue
        name=str(p.with_suffix(''))
        token=base.copy()
        token.update(focused(tests,name).encode())
        result[name]=dict(compiler=pin,sha256=token.hexdigest())
    return result

def trials(path):
    with path.open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert len(rows)==LIMIT and all(row['result'] in ('refused','SURVIVED') for row in rows)
    for row in rows:
        assert row['source']==Path(row['file']).read_text().splitlines()[int(row['line'])-1].strip()
    return rows

def sweep(work,pin):
    cache=Path('oracle/mutation-pins.json')
    pins=json.loads(cache.read_text()) if cache.is_file() else {}
    current=keys(pin)
    table=Path('mutations.tsv')
    previous=table.read_text().splitlines(True) if table.is_file() else []
    fresh=[]
    for name,identity in current.items():
        old=[s for s in previous if s.startswith(name+'.lsrk\t')]
        digest=hashlib.sha256(''.join(old).encode()).hexdigest()
        if len(old)==LIMIT and pins.get(name)==dict(identity,trials=digest):
            (work/name).parent.mkdir(parents=True,exist_ok=True)
            (work/(name+'.tsv')).write_text(previous[0]+''.join(old))
        else:
            fresh.append(name)
    sample(work,fresh)
    data=[]
    for name,identity in current.items():
        path=work/(name+'.tsv')
        rows=trials(path)
        assert all(r['file']==name+'.lsrk' for r in rows)
        data.extend(rows)
        identity['trials']=hashlib.sha256(path.read_text().split('\n',1)[1].encode()).hexdigest()
    table.write_text('\t'.join(data[0])+'\n'+''.join('\t'.join(r.values())+'\n' for r in data))
    cache.write_text(json.dumps(current,indent=2)+'\n')
    survived=[r for r in data if r['result']=='SURVIVED']
    notes=Path('mutation-survivors.tsv')
    reasons={}
    if notes.exists():
        with notes.open() as f:
            for r in csv.DictReader(f,delimiter='\t'):
                assert r['reason'].strip()
                reasons[tuple(r[k] for k in ('file','line','was','became'))]=r['reason']
    missing=[r for r in survived if tuple(r[k] for k in ('file','line','was','became')) not in reasons]
    return dict(command='kmutate FILE.lsrk --root . '+' '.join(OPTIONS),files=list(current),total=len(data),
                refused=len(data)-len(survived),survivors=survived,ok=not missing and len(reasons)==len(survived),
                swept=fresh,retained=[n for n in current if n not in fresh],inputs=current)

if __name__=='__main__':
    assert sys.argv[1:] in (['mutant'],['mutant','fast'])
    sys.exit(child(sys.argv[-1]=='fast'))
