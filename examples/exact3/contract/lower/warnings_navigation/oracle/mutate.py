"""Replay fixed Rust answers in each mutated copy and bind receipts to their inputs."""
import csv,io,json,os,shlex,subprocess,tempfile
from pathlib import Path
import fault,probe as abi
from join_wn import root,lower,library,join
from fault import digest,src

def probe(work,laser,raw,source,damaged=None):
    fault.prepare(work,laser,source)
    abi.replay(raw,damaged)

def inputs():
    files=[src/name for name in ('probe.py','fault.py','join_wn.py','mutate.py',
        'tests.lsrk','stock.tsv','vectors.tsv')]+[root/'sources.txt']
    files+=sorted((root/'vendor').rglob('*.lsrk'))
    return dict(laser=os.environ['K_PIN'],joined=digest(library().encode()),
        types=digest((lower/'types.lsrk').read_bytes()),
        prelude=digest(join.library(syntax=True).encode()),
        join=digest((lower/'oracle/join.py').read_bytes()),
        files={str(p.relative_to(root)):digest(p.read_bytes()) for p in files})

# These are in addition to the random faults. Use the same compiled probe
# with only this operation's vectors. A compiler failure is not a detection.
targets=[
    ('M2','navigation_back',3,'w[i]==5 or w[i]==6','w[i]==5'),
    ('M4','header_bar',5,'w[e+4]>=7','w[e+4]>=8'),
    ('M6','launch',7,'level<4','level<3'),
    ('M8','launch',7,'(w[i+6]&2147483647)==0','w[i+6]==0')]
def targeted(work):
    source=library()
    raw=(src/'vectors.tsv').read_text()
    laser=os.environ['LASER']
    before=Path.cwd()
    cache=work.parent/'wn-mutations'
    caught=[]
    try:
        fault.run(cache,laser,source,raw)
        for name,unit,op,was,now in targets:
            part=join.joined(root/(unit+'.lsrk')).expandtabs(2)
            assert source.count(part)==part.count(was)==1
            changed=source.replace(part,part.replace(was,now))
            cases=''.join(row for row in raw.splitlines(True) if row.startswith(str(op)+'\t'))
            assert cases
            try:
                fault.run(cache,laser,changed,cases)
            except SystemExit:
                caught.append(name)
                print(name,'refused',flush=True)
            else:
                raise AssertionError(name+' survived')
    finally:
        os.chdir(before)
    return caught

def sweep(work,path):
    output=work/(path.stem+'.tsv')
    output.unlink(missing_ok=True)
    cmd=['kmutate',path.name,'--root','.','--fast','python3 -B oracle/fault.py focused',
        '--run','python3 -B oracle/fault.py all','--max','5','--jobs','2',
        '--seed','1','--timeout','600','--out',str(output)]
    print(shlex.join(cmd[:-2]),flush=True)
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        env=dict(os.environ,WN_LOWER=str(lower),TMPDIR=str(work),
            WN_MUTANT_FILE=path.name,WN_FAILURES=tmp)
        p=subprocess.run(cmd,cwd=root,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (work/(path.stem+'.mutation.log')).write_text(p.stdout)
        print(p.stdout[-800:],flush=True)
        assert p.returncode in (0,1) and output.is_file(),p.stdout[-800:]
        log=output.read_text()
        rows=list(csv.DictReader(io.StringIO(log),delimiter='\t'))
        refused=sum(r['result']=='refused' for r in rows)
        survived=sum(r['result']=='SURVIVED' for r in rows)
        assert rows and refused+survived==len(rows),log
        assert len(list(Path(tmp).iterdir()))>=refused,'refusal without a compiled mismatch: '+log
        return dict(file=path.name,sha256=digest(path.read_bytes()),command=shlex.join(cmd[:-2]),
            seeded=len(rows),refused=refused,survived=survived,log=log)

def mutations(work):
    key=inputs()
    dest=work/'mutations.json'
    report=dict(inputs=key,results={})
    for saved in (src/'mutations.json',dest):
        if saved.is_file():
            old=json.loads(saved.read_text())
            if isinstance(old,dict) and old.get('inputs')==key:
                report=old
                break
    if 'targeted' not in report:
        report['targeted']=targeted(work)
        dest.write_text(json.dumps(report,indent=2)+'\n')
    assert report['targeted']==[t[0] for t in targets]
    files=sorted(root.glob('*.lsrk'))
    for path in files:
        result=report['results'].get(path.name,{})
        if result.get('sha256')!=digest(path.read_bytes()):
            result=sweep(work,path)
            report['results'][path.name]=result
            dest.write_text(json.dumps(report,indent=2)+'\n')
        assert result['seeded']>1 and result['seeded']==result['refused']+result['survived']
    assert set(report['results'])=={p.name for p in files}
    # Only a specific documented equivalence may remain. Stale ledger
    # entries fail too, even when all recorded faults are refused.
    fields=('file','line','was','became')
    def identity(row):return tuple(row[key] for key in fields)
    ledger=(root/'mutation-survivors.tsv').read_text()
    documented=list(csv.DictReader(io.StringIO(ledger),delimiter='\t'))
    assert all(r['reason'].strip() for r in documented)
    unresolved=[]
    for name,result in report['results'].items():
        records=list(csv.DictReader(io.StringIO(result['log']),delimiter='\t'))
        assert len(records)==result['seeded'] and all(r['file']==name for r in records)
        assert sum(r['result']=='refused' for r in records)==result['refused']
        assert sum(r['result']=='SURVIVED' for r in records)==result['survived']
        unresolved.extend(identity(r) for r in records if r['result']=='SURVIVED')
    assert sorted(unresolved)==sorted(map(identity,documented)),unresolved
    report['equivalent']=documented
    dest.write_text(json.dumps(report,indent=2)+'\n')
    return report

def diagnostic_faults(work,laser,raw,source):
    import re
    damaged={}
    original=source
    for path in sorted(root.glob('*.lsrk')):
        for key in re.findall(r'b"((?:lower|warn)-[a-z-]+)"',path.read_text()):
            token='b"'+key+'"'
            # Foundation may also name the ID in its ranking table.
            assert path.read_text().count(token)==1
            offset=original.index(path.read_text().expandtabs(2).strip())
            pos=source.index(token,offset)+2
            source=source[:pos]+'_'+source[pos+1:]
            damaged[key]=0
    before=Path.cwd()
    try:
        probe(work.parent/'wn-mutations',laser,raw,source,damaged)
    finally:
        os.chdir(before)
    assert len(damaged)==15 and all(damaged.values()),damaged
    (work/'diagnostics.json').write_text(json.dumps(damaged,indent=2))
    print('observed diagnostic ID faults',damaged,flush=True)
    return damaged
