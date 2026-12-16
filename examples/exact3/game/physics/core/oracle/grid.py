"""Compare the shared sweep generator's complete flight and authored-shape captures."""
import csv,hashlib,os,re,subprocess,tempfile
from pathlib import Path
from bypass import executables

def cases(file):
    return {name:bool(ignore) for ignore,name in re.findall(
        r'#\[test\]\s*(#\[ignore[^\]]*\]\s*)?fn (\w+)\(',file.read_text())}

def run_fixture(tier,test,ignored,ids,root,bins,envs,division,suffixes):
    # One private directory per side. The fixture uses the same stem in
    # different families and chooses both clock divisions when unset.
    results=[]
    laws=[]
    for side,(binary,cwd),env in zip(('stock','live'),bins,envs):
        folder=root/side
        folder.mkdir()
        calls=root/'calls'
        ctx=dict(env,SWEEP_FAMILY=test.split('::')[-1],SWEEP_CASES=','.join(map(str,ids)))
        ctx.pop('SWEEP_DIVISIONS',None)
        ctx.pop('SWEEP_RECORD',None)
        if division==[1]:ctx['SWEEP_DIVISIONS']='1'
        if ignored and suffixes:ctx['SWEEP_RECORD']=str(folder)
        if side=='live':
            calls.write_text('')
            ctx['PC_CALLS']=str(calls)
        cmd=[str(binary),test,'--exact','--test-threads=1']
        if ignored:cmd.append('--ignored')
        if division==[1]:cmd.append('--nocapture')
        r=subprocess.run(cmd,cwd=cwd,env=ctx,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        expected=f'test {test} ... '
        if division!=[1]:expected+='ok'
        assert not r.returncode and '1 passed;' in r.stdout and expected in r.stdout,(tier,test,ids,r.stdout[-850:])
        results.append(cmd)
        laws.append(re.findall(r'product-law [^\n]*',r.stdout))
    assert laws[0]==laws[1],(tier,test,ids,laws)
    reached={line.split('\t')[1] for line in calls.read_text().splitlines() if line.startswith(test+'\t')}
    assert reached,('no K returns',tier,test,ids)
    expected={f'{i}-{d}.{suffix}' for i in ids for d in division for suffix in suffixes} if ignored else set()
    for side in ('stock','live'):
        names={p.name for p in (root/side).iterdir()}
        assert names==expected,(side,test,sorted(expected-names)[:6],sorted(names-expected)[:6])
    return reached,sorted(expected),results,laws[0]

def compare_grid(tier,bins,envs,src,out,limit=None,products=False):
    shared=src/'tests/shared'/('contact_product.rs' if products else 'sweep_families.rs')
    tests=cases(shared)
    manifest=src/'tests/sweep/families.csv'
    bank=('product','cross') if products else ('grid',)
    rows={row['family']:int(row['cases']) for row in csv.DictReader(manifest.open())
          if row['set'] in bank and row['tier']==tier[0]}
    assert tests and {name for name,ignored in tests.items() if ignored}<=rows.keys()
    targets={'sweep_families::generated::'+name:flag for name,flag in tests.items()}
    # The tier wrappers drive mesh_cases, chain_cases and sliver_rec.
    for name in ('mesh_regions','chain_regions','oblique_slivers'):
        if name in rows:targets['sweep_families::'+name]=True
    if products:assert set(tests)==set(rows) and all(tests.values())
    report=dict(calls={},tests=[],families={},trajectories=0,bytes=0,
                manifest_sha256=hashlib.sha256(manifest.read_bytes()).hexdigest())
    for test,ignored in targets.items():
        name=test.split('::')[-1]
        count=rows[name] if ignored else 1
        if limit:count=min(limit,count)
        dig=hashlib.sha256()
        seen=set()
        size=0
        division=([1] if products else [1,64]) if ignored else []
        batch=512 if products else 16
        suffixes=['geo','bin']
        if products and name not in ('parallel_corridors','successive_carriers'):suffixes.append('path')
        diagnostics=[]
        # Capture both endpoints and uniformly spaced interior seeds. The
        # remaining product inputs still run both unmodified test binaries
        # including the per-seed reload and product-law assertions.
        selected=sorted({i*(count-1)//63 for i in range(64)}) if products else []
        sampled=set(selected)
        remainder=[i for i in range(count) if i not in sampled]
        groups=[(selected,suffixes)] if selected else []
        groups.extend((remainder[i:i+batch],[] if products else suffixes)
                      for i in range(0,len(remainder),batch))
        assert sorted(i for ids,_ in groups for i in ids)==list(range(count))
        for ids,record in groups:
            with tempfile.TemporaryDirectory(dir=out) as folder:
                root=Path(folder)
                reached,files,cmd,laws=run_fixture(tier,test,ignored,ids,root,bins,envs,division,record)
                diagnostics.extend(laws)
                seen.update(reached)
                for path in files:
                    a=(root/'stock'/path).read_bytes()
                    b=(root/'live'/path).read_bytes()
                    assert a==b,(tier,test,path,len(a),len(b))
                    dig.update(path.encode()+b'\0'+len(a).to_bytes(8,'little')+a)
                    size+=len(a)
        report['calls'][test]=sorted(seen)
        report['tests'].append([test,'ok'])
        report['families'][test]=dict(commands=cmd,count=count,batch=batch,
            divisions=division,bytes=size,sha256=dig.hexdigest() if ignored else None)
        if products:
            report['families'][test].update(product_law=diagnostics,recorded=selected)
            print(tier,name,count,'seeds,',len(diagnostics),'matching law diagnostics',flush=True)
        if ignored:report['trajectories']+=count*len(division)
        report['bytes']+=size
    print(tier,len(tests),'product fixtures,' if products else 'shared sweep cases plus tier wrappers,',report['trajectories'],
          'trajectories,',report['bytes'],'matching capture bytes',flush=True)
    return report

def run(report,wd,env,out,s):
    report['grid']={}
    report['products']={}
    def compare_tier(tier):
        args=['cargo','test','--offline','--locked','-p','exact-game-physics-'+tier,'--lib','--']
        bins=[]
        for workspace,ctx in [(s/'stock/game',os.environ),(wd,env)]:
            binary,=executables(args,workspace,ctx)
            bins.append(binary)
        return bins,args
    def compare(tier):
        bins,args=targets[tier]
        for key in ('grid','products'):
            data=compare_grid(tier,bins,[os.environ,env],wd/'physics/core',out,products=key=='products')
            data['build']=args[:-1]+['--no-run','--message-format=json']
            report[key][tier]=data

    # Build the two executables serially. The read-only test runs have
    # distinct call logs and capture directories in each tier.
    from concurrent.futures import ThreadPoolExecutor

    targets={tier:compare_tier(tier) for tier in ('2d','3d')}
    with ThreadPoolExecutor(max_workers=2) as pool:
        list(pool.map(compare,targets))
