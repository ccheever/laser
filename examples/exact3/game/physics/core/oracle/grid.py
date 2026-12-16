"""Compare the shared sweep generator's complete flight and authored-shape captures."""
import csv,hashlib,os,re,subprocess,tempfile
from pathlib import Path
from bypass import executables

def cases(file):
    return {name:bool(ignore) for ignore,name in re.findall(
        r'#\[test\]\s*(#\[ignore[^\]]*\]\s*)?fn (\w+)\(',file.read_text())}

def run_fixture(tier,test,ignored,ids,root,bins,envs):
    # One private directory per side. The fixture uses the same stem in
    # different families and chooses both clock divisions when unset.
    results=[]
    for side,(binary,cwd),env in zip(('stock','live'),bins,envs):
        folder=root/side
        folder.mkdir()
        calls=root/'calls'
        ctx=dict(env,SWEEP_FAMILY=test.split('::')[-1],SWEEP_CASES=','.join(map(str,ids)))
        ctx.pop('SWEEP_DIVISIONS',None)
        ctx.pop('SWEEP_RECORD',None)
        if ignored:ctx['SWEEP_RECORD']=str(folder)
        if side=='live':
            calls.write_text('')
            ctx['PC_CALLS']=str(calls)
        cmd=[str(binary),test,'--exact','--test-threads=1']
        if ignored:cmd.append('--ignored')
        r=subprocess.run(cmd,cwd=cwd,env=ctx,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        assert not r.returncode and '1 passed;' in r.stdout and f'test {test} ... ok' in r.stdout,(tier,test,ids,r.stdout[-850:])
        results.append(cmd)
    reached={line.split('\t')[1] for line in calls.read_text().splitlines() if line.startswith(test+'\t')}
    assert reached,('no K returns',tier,test,ids)
    expected={f'{i}-{d}.{suffix}' for i in ids for d in (1,64) for suffix in ('geo','bin')} if ignored else set()
    for side in ('stock','live'):
        names={p.name for p in (root/side).iterdir()}
        assert names==expected,(side,test,sorted(expected-names)[:6],sorted(names-expected)[:6])
    return reached,sorted(expected),results

def compare_grid(tier,bins,envs,src,out,limit=None):
    shared=src/'tests/shared/sweep_families.rs'
    tests=cases(shared)
    manifest=src/'tests/sweep/families.csv'
    rows={row['family']:int(row['cases']) for row in csv.DictReader(manifest.open())
          if row['set']=='grid' and row['tier']==tier[0]}
    assert tests and {name for name,ignored in tests.items() if ignored}<=rows.keys()
    targets={'sweep_families::generated::'+name:flag for name,flag in tests.items()}
    # The tier wrappers drive mesh_cases, chain_cases and sliver_rec.
    for name in ('mesh_regions','chain_regions','oblique_slivers'):
        if name in rows:targets['sweep_families::'+name]=True
    report=dict(calls={},tests=[],families={},trajectories=0,bytes=0,
                manifest_sha256=hashlib.sha256(manifest.read_bytes()).hexdigest())
    for test,ignored in targets.items():
        name=test.split('::')[-1]
        count=rows[name] if ignored else 1
        if limit:count=min(limit,count)
        dig=hashlib.sha256()
        seen=set()
        size=0
        for first in range(0,count,16):
            ids=list(range(first,min(first+16,count)))
            with tempfile.TemporaryDirectory(dir=out) as folder:
                root=Path(folder)
                reached,files,cmd=run_fixture(tier,test,ignored,ids,root,bins,envs)
                seen.update(reached)
                for path in files:
                    a=(root/'stock'/path).read_bytes()
                    b=(root/'live'/path).read_bytes()
                    assert a==b,(tier,test,path,len(a),len(b))
                    dig.update(path.encode()+b'\0'+len(a).to_bytes(8,'little')+a)
                    size+=len(a)
        report['calls'][test]=sorted(seen)
        report['tests'].append([test,'ok'])
        report['families'][test]=dict(commands=cmd,count=count,batch=16,
            divisions=[1,64] if ignored else [],bytes=size,sha256=dig.hexdigest() if ignored else None)
        if ignored:report['trajectories']+=count*2
        report['bytes']+=size
    print(tier,len(tests),'shared sweep cases plus tier wrappers,',report['trajectories'],
          'trajectories,',report['bytes'],'matching capture bytes',flush=True)
    return report

def run(report,wd,env,out,s):
    report['grid']={}
    for tier in ('2d','3d'):
        args=['cargo','test','--offline','--locked','-p','exact-game-physics-'+tier,'--lib','--']
        bins=[]
        for workspace,ctx in [(s/'stock/game',os.environ),(wd,env)]:
            binary,=executables(args,workspace,ctx)
            bins.append(binary)
        data=compare_grid(tier,bins,[os.environ,env],wd/'physics/core',out)
        data['build']=args[:-1]+['--no-run','--message-format=json']
        report['grid'][tier]=data
