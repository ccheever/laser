from pathlib import Path
import json, os, re, shlex, shutil, struct, subprocess, sys
sys.path.append(str(Path('../oracle').resolve()))
from pins import pins

root = Path.cwd()
laser = Path(os.environ['LASER']).resolve()
work = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'cp_rows'
work.mkdir(exist_ok=True,parents=True)
os.environ['TMPDIR']=str(work)
mode = sys.argv[1] if len(sys.argv)>1 else 'all'
identity={}
if mode!='k':
    rust=Path(os.environ['RUST_TREE']).resolve()
    src=rust/'engine/core-plan/src'
    identity=pins(rust,laser)
    assert identity['compiler']==os.environ.get('K_PIN',identity['compiler'])
evidence=dict(**identity,rungs={'1':[],'2':[],'3':[]})

def run(r,*args,refuse=False,**fields):
    cmd=shlex.join(list(map(str,args))).replace(sys.executable,'python3').replace(str(laser),'$LASER').replace(str(root),'$PORT').replace(str(root.parent),'$PORT/..')
    result=subprocess.run(args,cwd=work,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    log=result.stdout
    if args[0]=='rustc' and 'maps.rs' in args: cmd='rustc --edition=2021 maps.rs $CARGO_ARTIFACTS'
    if args[0]=='rustc' and 'trace.rs' in args: cmd='rustc --edition=2021 -O -Cdebug-assertions=yes trace.rs -L abi -lstatic=cprows -lstatic=patch -lstatic=rowstore -lstatic=cohort $CARGO_ARTIFACTS'
    row=dict(command=cmd,exit=result.returncode,**fields)
    evidence['rungs'][str(r)].append(row)
    if m:=re.search(r'(\d+)/(\d+) (?:CheckIr sites approved|sites Lean-certified)|LEAN (\d+)/(\d+)',log):
        a,b=[int(x) for x in m.groups() if x]
        row.update(approved=a,residual=b-a)
    if m:=re.search(r'(\d+)/(\d+) passed',log):
        row.update(passed=int(m[1]),total=int(m[2]))
    if refuse:
        row['refused']=bool(result.returncode and m and int(m[1])<int(m[2]))
    print(row,flush=True)
    if (refuse and not row['refused']) or (not refuse and result.returncode):
        print(log[-3000:])
        row['error']=log[-2000:].replace(str(work),'$BUILD')
        raise RuntimeError(cmd)
    return log

def oracle():
    runs=(src/'state/rows/runs.rs').read_text()
    original=re.search('fn steady_runs.*?\n}',runs,re.S)[0]
    (work/'original.rs').write_text(original)
    test=(src/'state_work_tests.rs').read_text().split('fn kept_rows_equal_a_cold_boot_after_every_edit()')[1]
    lists=re.search('let lists: .*?\n    ];',test,re.S)[0]
    walk=re.search('let walk = .*?;',test)[0]
    (work/'walk.rs').write_text('{'+lists+walk+'(lists,walk)}')
    assert (work/'walk.rs').read_text()==Path('oracle/walk.rs').read_text().rstrip()
    shutil.copy('oracle/steady.rs',work)
    run(2,'rustc','--edition=2021','-O','steady.rs','-L','abi','-lstatic=cprows')
    if mode=='bench':
        pairs=[]
        for i in range(7):
            row={}
            for arm in (['rust','k'] if i%2==0 else ['k','rust']):
                code='import subprocess,resource;print(subprocess.check_output(["./steady","'+arm+'"],text=True).strip(),resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)'
                ns,checksum,count,rss=map(int,subprocess.check_output([sys.executable,'-c',code],cwd=work).split())
                row[arm]=dict(ns=ns,checksum=checksum,calls=count,ru_maxrss=rss)
            assert row['rust']['checksum']==row['k']['checksum']
            print(row,flush=True)
            pairs.append(row)
        (work/'baseline.json').write_text(json.dumps(dict(workload='weighted surviving runs',pairs=pairs,**identity),indent=2)+'\n')
        return
    rows=run(2,'./steady','vectors')
    path=Path('oracle/steady.tsv')
    if mode=='harvest': path.write_text(rows)
    assert rows==path.read_text()
    evidence['rungs']['2'][-1].update(vectors=len(rows.splitlines()))

def literal(values,width=1):
    return 'b"'+''.join('\\x%02x'%x for v in values for x in v.to_bytes(width,'little'))+'"'

def replay():
    s=Path('oracle/replay.lsrk').read_text()
    s+='\npub fn test_cp_rows_steady() -> u32:\n\tfacets fuel\n'
    for i,line in enumerate(Path('oracle/steady.tsv').read_text().splitlines()):
        w,f=map(json.loads,line.split('\t'))
        s+=f'\tif not cp_rows_trial(words: {literal(w,4)}, expected: {literal(f)}): return {i+1}\n'
    return s+'\treturn 0\n'

def main():
    from source import source as joined,check_base
    check_base()
    if mode!='k':run(1,sys.executable,"-B",root/"oracle/coverage_check.py")
    source=joined()
    import owners
    for name in owners.units:owners.build(work,run,name)
    (work/'store.lsrk').write_text(source+'\n'+Path('owner.lsrk').read_text())
    run(1,laser,'build','store.lsrk','--release','--lean','--owner','CpRowsIndex','--symbol-prefix','cp_CpRowsIndex_','--emit-abi','abi','--static-lib','abi/librowstore.a')
    (work/'rows.lsrk').write_text(source)
    run(1,laser,'build','rows.lsrk','--release','--lean','--emit-abi','abi','--static-lib','abi/libcprows.a')
    if mode!='k':oracle()
    if mode=='bench':return
    import maps,trace
    import cohort
    cohort.portable(work,run,laser,evidence)
    if mode not in ('dev','k'):
        count=maps.harvest(rust,work,run,mode)
        evidence['rungs']['2'][-1].update(vectors=count)
        count=trace.harvest(src,work,run,mode)
        evidence['rungs']['2'][-1].update(vectors=count)
        transfers=int(run(2,'./trace','transfers'))
        assert transfers==4096
        evidence['rungs']['2'][-1].update(compared=transfers)
        evidence['rungs']['2'].append(trace.refuse_skips(work))
        groups=int(run(2,'./trace','groups'))
        assert groups>0
        evidence['rungs']['2'][-1].update(compared=groups)
        generated=int(run(2,'./trace','generate'))
        assert generated>=1000000
        evidence['rungs']['2'][-1].update(generated=generated)
    suite=source+replay()+maps.suite(literal)+trace.suite(literal)+Path('oracle/decisions.lsrk').read_text()+Path('oracle/walk.lsrk').read_text()+owners.tests()+Path("oracle/sequence.lsrk").read_text()+Path("oracle/grouping.lsrk").read_text()+Path("oracle/moves.lsrk").read_text()+Path("oracle/key.lsrk").read_text()+Path("oracle/run_edges.lsrk").read_text()
    from source import select
    suite+=Path('oracle/page_views.lsrk').read_text()
    suite+=select('../types.lsrk','CpMountedRegion CpRegionChange')
    suite+=owners.inline(Path('../shared/mounted.lsrk').read_text())+Path('oracle/mounted.lsrk').read_text()
    total=suite.count('pub fn test_cp_rows')
    (work/'suite.lsrk').write_text(suite)
    run(1,laser,'verify','suite.lsrk','--lean')
    result=json.loads(run(2,laser,'test','suite.lsrk','--pilot-fuel','200000000','--json'))
    assert result['ok'] and len(result['entries'])==1 and result['entries'][0]['status']=='complete'
    evidence['rungs']['2'][-1].update(passed=result['passed'],total=total)
    assert evidence['rungs']['2'][-1]['passed']==total
    run(1,laser,'build','suite.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg','-zstack-size=2097152','-o','suite.wasm')
    assert int(run(2,'node',root/'oracle/wasm.js',passed=total))==total
    if mode not in ('all','replay'):return
    for before,after in [('before.weight>add','before.weight>=add'),('total>highest','total>=highest')]:
        assert source.count(before)==1
        (work/'fault.lsrk').write_text((Path('runs.lsrk').read_text()+replay()).replace(before,after))
        run(2,laser,'test','fault.lsrk',mutation=[before,after],refuse=True)

    run(2,sys.executable,'-B',root/'oracle/gate.py')
    import bypass
    bypass.audit(work,evidence['rungs']['2'])
    subprocess.run([sys.executable,'-B','oracle/snapshots.py'],check=True)
    import mutant
    mutant.check(evidence['rungs']['2'])
    import sweep_inputs
    cached=sweep_inputs.verify(identity['compiler'])
    print(cached,flush=True)
    evidence['rungs']['2'].append(cached)
    if mode=='replay':return
    import integration
    integration.check(work,rust,evidence['rungs']['3'])

if __name__=='__main__':
    try: main()
    finally:
        if mode=='all': (work/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
