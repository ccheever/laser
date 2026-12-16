"""Exhaustive kmutate sweeps, each keyed to exactly what it ran on.

A sweep row counts for a K file only while the file's text, the compiler
pin and every vendored or shared input equal the recorded key, and while
the replay suite still holds every test body the sweep ran. Adding a test
can only refuse more faults. A survivor is either refused by a recheck
under a larger suite or explained in mutation-survivors.tsv.

    python3 -B oracle/sweep.py run FILE...       sweep every fault of FILE
    python3 -B oracle/sweep.py recheck FILE...   rerun survivors of FILE
    python3 -B oracle/sweep.py verify            check the committed record
"""
import csv, hashlib, importlib.machinery, importlib.util, json, os, re, shutil, subprocess, sys, tempfile
from pathlib import Path as P
sys.path.insert(0,str(P(__file__).resolve().parent))
# Keys come from this checkout's staging code, also when reading a frozen copy.
from stage import grants_text

RESULTS=P('mutation-results.tsv')
SURVIVORS=P('mutation-survivors.tsv')
RECORD=P('oracle/sweep.json')
SUITES=P('oracle/suites')
FIELDS=['file','line','class','was','became','result','seconds','source','suite']

def sha(data):
    return hashlib.sha256(data).hexdigest()

def kmutate():
    path=shutil.which('kmutate')
    assert path,'kmutate is not on PATH'
    loader=importlib.machinery.SourceFileLoader('kmutate_tool',path)
    spec=importlib.util.spec_from_loader('kmutate_tool',loader)
    module=importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    return module

def sources():
    return sorted(p.name for p in P('.').glob('*.lsrk'))

def dependencies(group=None):
    group=group or P.cwd()
    files=[group.parent/'types.lsrk',group.parent/'sanitize/sanitize.lsrk',group.parent/'shared/file_map.lsrk',
           *sorted(P('vendor/base').rglob('*.lsrk')),*sorted(P('vendor/contract').rglob('*.lsrk'))]
    # The grants module is keyed by its staged text, the same for either layout.
    return sha(json.dumps([[str(f.relative_to(group.parent) if f.is_absolute() else f),sha(f.read_bytes())]
                           for f in files]+[['web_modules_grants.lsrk',sha(grants_text().encode())]]).encode())

def suite():
    """The replay suite as a set of test bodies, independent of numbering."""
    sys.path.insert(0,'oracle')
    from check import replay
    from vectors import replay as cases
    bodies=set()
    for source in ['\n'.join(replay()),'\n'.join(cases()),P('oracle/private.lsrk').read_text()]:
        # Each top-level item counts alone, so a changed helper never hides
        # inside the test before it. Tests drop their numbered header line.
        for part in re.split(r'(?m)^(?=\S)',source):
            part=part.strip()
            if not part or part.startswith('//'): continue
            if part.startswith('pub fn test_'): part=part.split('\n',1)[1].strip()
            bodies.add(sha(part.encode()))
    return sorted(bodies)

def save_suite():
    bodies=suite()
    ident=sha('\n'.join(bodies).encode())[:16]
    SUITES.mkdir(exist_ok=True)
    path=SUITES/(ident+'.json')
    if not path.exists(): path.write_text(json.dumps(bodies,indent=0)+'\n')
    return ident

def key(name):
    return dict(source=sha(P(name).read_bytes()),compiler_pin=os.environ['K_PIN'],dependencies=dependencies())

def table(path):
    if not path.exists(): return []
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))

def write(rows):
    with RESULTS.open('w') as out:
        w=csv.DictWriter(out,FIELDS,delimiter='\t',lineterminator='\n')
        w.writeheader()
        w.writerows(sorted(rows,key=lambda r:(r['file'],int(r['line']),r['was'],r['became'],r['suite'])))

def ident(row):
    return (row['file'],row['line'],row['was'],row['became'])

def command():
    return 'python3 -B oracle/mutate.py --trial'

def run(names,jobs):
    record=json.loads(RECORD.read_text()) if RECORD.exists() else {}
    # Rows without a suite predate exhaustive sweeps; a sweep supersedes them.
    rows=[r for r in table(RESULTS) if r['file'] not in names and r.get('suite')]
    current=save_suite()
    for name in names:
        out=P(os.environ['TMPDIR'])/('sweep-'+P(name).stem+'.tsv')
        args=['kmutate',name,'--root','.','--run',command(),'--jobs',str(jobs),'--seed','1241','--max','1000000','--out',str(out)]
        print(' '.join(args),flush=True)
        status=subprocess.run(args,env=dict(os.environ,MODULES_ROOT=str(P.cwd()))).returncode
        new=table(out)
        for r in new: r['suite']=current
        rows.extend(new)
        record[name]=dict(key(name),suite=current,faults=len(new),exit=status,command=' '.join(args).replace(os.environ['TMPDIR'],'$TMPDIR'))
    write(rows)
    RECORD.write_text(json.dumps(record,indent=2,sort_keys=True)+'\n')

def adopt(frozen,results,names):
    """Take sweeps run by kmutate in a frozen copy of a committed revision."""
    record=json.loads(RECORD.read_text()) if RECORD.exists() else {}
    # Rows without a suite predate exhaustive sweeps; a sweep supersedes them.
    rows=[r for r in table(RESULTS) if r['file'] not in names and r.get('suite')]
    here=P.cwd()
    os.chdir(frozen)
    try:
        ran=save_suite()
        bodies=(SUITES/(ran+'.json')).read_text()
        keys={name:key(name) for name in names}
    finally:
        os.chdir(here)
    SUITES.mkdir(exist_ok=True)
    (SUITES/(ran+'.json')).write_text(bodies)
    revision=(P(frozen).parents[1]/'REVISION').read_text().strip()
    for name in names:
        assert keys[name]==key(name),(name,'the frozen copy differs from this checkout')
        new=table(P(results)/(P(name).stem+'.tsv'))
        log=(P(results)/(P(name).stem+'.log')).read_text()
        for r in new: r['suite']=ran
        rows.extend(new)
        record[name]=dict(keys[name],suite=ran,faults=len(new),revision=revision,
                          command='kmutate '+name+' --root . --run \'. "$LANE_ROOT/lane-env.sh"; python3 -B oracle/mutate.py --trial\' --jobs 2 --max 100000 --seed 1241',
                          summary=log.strip().splitlines()[-1] if log.strip() else '')
    write(rows)
    RECORD.write_text(json.dumps(record,indent=2,sort_keys=True)+'\n')

def variants(name):
    """Every fault kmutate seeds in name, as (identity, mutated text)."""
    km=kmutate()
    src=P(name).read_text()
    out=[]
    for cls,s,e,rep in km.faults(src):
        line=src.count('\n',0,s)+1
        out.append(((name,str(line),src[s:e].strip(),rep.strip() or '(removed)'),src[:s]+rep+src[e:]))
    return out

def trial(name,text,root='.'):
    root=P(root).resolve()
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
        copy=P(d)/'modules'
        shutil.copytree(root,copy,ignore=shutil.ignore_patterns('target','.git'))
        (copy/name).write_text(text)
        env=dict(os.environ,MODULES_ROOT=str(root),KMUTATE_ROOT=str(copy))
        return subprocess.run(command(),shell=True,cwd=copy,env=env,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL).returncode

def snapshot():
    """Freeze the group and the shared files staging reads, so every trial
    of one recheck runs the suite its rows name."""
    current=save_suite()
    base=P(os.environ['TMPDIR'])/('recheck-'+current)/'web'
    if base.exists(): shutil.rmtree(base)
    group=P.cwd()
    shutil.copytree(group,base/'modules',ignore=shutil.ignore_patterns('target','.git'))
    for item in ('sanitize','shared'):
        shutil.copytree(group.parent/item,base/item)
    shutil.copy(group.parent/'types.lsrk',base/'types.lsrk')
    return current,base/'modules'

def recheck(names):
    """Rerun every survivor of names under the current suite.

    Faults that share a line, text and replacement are one identity. All of
    its variants run again, and its rows record how many still survive.
    """
    rows=[r for r in table(RESULTS) if r['file'] in names]
    current,root=snapshot()
    # A suite that fails on unchanged sources would count every mutant as refused.
    for name in names:
        assert trial(name,(root/name).read_text(),root)==0,('the unchanged suite fails',name)
    for name in names:
        pending={ident(r) for r in rows if r['file']==name and r['result']=='SURVIVED'}
        survived={}
        for identity,text in variants(name):
            if identity not in pending: continue
            code=trial(name,text,root)
            print(identity,'refused' if code else 'SURVIVED',flush=True)
            survived[identity]=survived.get(identity,0)+(code==0)
        for identity,count in survived.items():
            group=[r for r in rows if ident(r)==identity]
            for i,r in enumerate(group):
                r['result']='SURVIVED' if i<count else 'refused'
                r['suite']=current
    # Other files may have been adopted meanwhile; replace only these.
    write([r for r in table(RESULTS) if r['file'] not in names]+rows)
    shutil.rmtree(root.parent.parent)

def verify():
    record=json.loads(RECORD.read_text()) if RECORD.exists() else {}
    rows=table(RESULTS)
    explained={(r['file'],r['line'],r['was'],r['became']) for r in table(SURVIVORS) if r['reason'].strip()}
    have=set(suite())
    report=dict(files={},faults=0,refused=0,timeout=0,explained=0,unexplained=[],stale=[])
    for name in sources():
        meta=record.get(name)
        if not meta or any(meta[k]!=v for k,v in key(name).items()):
            report['stale'].append(name)
            continue
        mine=[r for r in rows if r['file']==name]
        seeded=variants(name)
        assert len(mine)==len(seeded)==meta['faults'],(name,len(mine),len(seeded),meta['faults'])
        lines=P(name).read_text().splitlines()
        for r in mine:
            assert r['source'].strip()==lines[int(r['line'])-1].strip(),r
            ran=set(json.loads((SUITES/(r['suite']+'.json')).read_text()))
            assert ran<=have,(name,r['suite'],'the current suite lost a test this row ran')
        counts=dict(faults=len(mine),refused=sum(r['result']=='refused' for r in mine),
                    timeout=sum(r['result']=='timeout' for r in mine))
        survived=[r for r in mine if r['result']=='SURVIVED']
        counts['explained']=sum(ident(r) in explained for r in survived)
        report['unexplained']+=[ident(r) for r in survived if ident(r) not in explained]
        report['files'][name]=dict(counts,compiler_pin=meta['compiler_pin'])
        for k in ('faults','refused','timeout','explained'): report[k]+=counts[k]
    report['ok']=not report['stale'] and not report['unexplained']
    return report

if __name__=='__main__':
    what=sys.argv[1]
    if what=='run': run(sys.argv[2:],int(os.environ.get('JOBS','2')))
    elif what=='recheck': recheck(sys.argv[2:])
    elif what=='verify':
        r=verify()
        print(json.dumps(r,indent=1))
        sys.exit(int(not r['ok']))
    elif what=='suite': print(save_suite())
    elif what=='adopt': adopt(sys.argv[2],sys.argv[3],sys.argv[4:])
