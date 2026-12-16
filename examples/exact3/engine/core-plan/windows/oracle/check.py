"""Build the portable test graph, replay Rust outputs and check native integration."""
import json, os, re, shutil, subprocess as sp, sys
from pathlib import Path
sys.path.insert(0, str((Path(os.environ.get('CP_WINDOWS_ROOT','.'))/'../oracle').resolve()))
from pins import pins

root = Path.cwd()
mode = sys.argv[1] if len(sys.argv)>1 else 'all'
laser = Path(os.environ['LASER']).resolve()
rust = Path(os.environ['RUST_TREE']).resolve()
src = rust/'engine/core-plan/src/state'
work = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'cp_windows'/'replay'
work.mkdir(parents=True,exist_ok=True)
os.environ['TMPDIR']=str(work)
identity = pins(rust,laser)
assert identity['compiler']==os.environ.get('K_PIN',identity['compiler'])
rungs = {'1':[], '2':[], '3':[]}
evidence = dict(**identity,rungs=rungs)

def run(r,*args,mutation=None):
    cmd=' '.join(map(str,args)).replace(str(laser),'$LASER').replace(str(root),'$PORT')
    if 'cases.rs' in args: cmd=' '.join(args[:4])+' $CARGO_ARTIFACTS' + (' -L abi -lstatic=windows -o linked' if 'linked' in args else '')
    p=sp.run(args,cwd=work,text=True,stdout=sp.PIPE,stderr=sp.STDOUT)
    log=p.stdout
    row=dict(command=cmd,exit=p.returncode)
    rungs[str(r)].append(row)
    if m:=re.search(r'(\d+)/(\d+) (?:CheckIr sites approved|sites Lean-certified)|LEAN (\d+)/(\d+)',log):
        a,b=[int(x) for x in m.groups() if x]
        row.update(approved=a,residual=b-a)
    if mutation: row.update(mutation=mutation)
    print(row,flush=True)
    if p.returncode and not mutation:
        row['error']=log[-2500:].replace(str(work),'$BUILD')
        raise RuntimeError(row)
    if len(args)>1 and args[1]=='test':
        result=json.loads(log)
        entry,=result['entries']
        assert entry['path']==args[2] and entry['status']=='complete',result
        row.update(passed=result['passed'],failed=result['failed'])
        if mutation:
            assert p.returncode==1 and result['failed'] and not result['ok'],result
            row["refused"]=True
        else:
            assert result['ok'] and result['passed'] and not result['failed'],result
    return log

def oracle():
    original=(src/'list/generations.rs').read_text()
    seed=re.search(r'retired: vec!(\[.*?\])',original)[1]
    dest=work/'state/list'
    dest.mkdir(exist_ok=True,parents=True)
    (dest/'generations.rs').write_text(original+'\nconst SEED:[u32;2]='+seed+';\n'+Path('oracle/mounts.rs').read_text())
    shutil.copy('oracle/oracle.rs',work)
    run(2,'rustc','--edition=2021','-O','oracle.rs')
    rows=run(2,'./oracle')
    file=Path('oracle/vectors.txt')
    if mode=='harvest': file.write_text(rows)
    assert file.read_text()==rows
    rungs['2'][-1].update(vectors=len(rows.splitlines()))
    return rows

def replay(rows):
    walk='fn cp_windows_expected_walk(i: u32) -> u64:\n'
    live=''
    j=0
    text='\npub fn test_cp_windows_next() -> u32:\n\tfacets no_gc\n'
    for i,row in enumerate(rows.splitlines(),1):
        if row.startswith('walk '):
            walk+=f'\tif i=={j}: return {row.split()[1]}\n'
            j+=1
            continue
        tag,x,y=row.split()
        if tag=='live':
            live+=f'\tif cp_windows_generation(live:, slot: {x})!={y}: return {i+10}\n'
            continue
        assert tag=='next'
        text+=f'\tif cp_windows_next({x})!={y}: return {i}\n'
    return text+'\treturn 0\n'+walk+'\treturn 0\n'+Path('oracle/mounts.lsrk').read_text().replace('\t// EXPECT LIVE',live)

def bench():
    original=(src/'list/generations.rs').read_text()
    step=re.search(r'match self.retired.pop\(\).*?\n        }',original,re.S)[0]
    (work/'step.rs').write_text(step)
    shutil.copy('oracle/bench.rs',work)
    run(2,'rustc','--edition=2021','-O','bench.rs','-L','abi','-lstatic=windows')
    pairs=[]
    for i in range(7):
        pair={}
        for name in (['rust','k'] if i%2==0 else ['k','rust']):
            code='import resource,subprocess;print(subprocess.check_output(["./bench","'+name+'"],text=True).strip(),resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)'
            ns,total,rss=map(int,sp.check_output([sys.executable,'-c',code],cwd=work).split())
            pair[name]=dict(ns=ns,checksum=total,ru_maxrss=rss)
        assert pair['k']['checksum']==pair['rust']['checksum']
        pairs.append(pair)
        print(pair,flush=True)
    Path('baseline.json').write_text(json.dumps(dict(**identity,workload='1M next generations',pairs=pairs),indent=2)+'\n')

def main():
    from source import source as join
    source=join()
    (work/'mount.lsrk').write_text(Path('generations.lsrk').read_text()+Path('owner.lsrk').read_text())
    run(1,laser,'build','mount.lsrk','--owner','CpWindowsMounts','--symbol-prefix','cp_CpWindowsMounts_','--release','--lean','--emit-abi','abi','--static-lib','abi/libmount.a')
    (work/'windows.lsrk').write_text(source)
    run(1,laser,'build','windows.lsrk','--release','--lean','--emit-abi','abi','--static-lib','abi/libwindows.a')
    if mode=='bench': return bench()
    import harvest, bypass
    from source import index_source, zero_source
    zero=zero_source()
    (work/'zero.lsrk').write_text(zero+Path('zero_owner.lsrk').read_text())
    run(1,laser,'build','zero.lsrk','--owner','CpWindowsZeroes','--symbol-prefix','cp_CpWindowsZeroes_','--release','--lean','--emit-abi','abi','--static-lib','abi/libzero.a')
    harvest.zeroes(src,work,mode,run,rungs)
    harvest.scroll(src,work,mode,run,rungs)
    bypass.audit(work,rungs['2'])
    libs=harvest.cases(src,work,rust,mode,run,rungs)
    shutil.copy('oracle/probe.rs',work)
    run(2,'rustc','--edition=2021','probe.rs','-L','abi','-lstatic=mount')
    run(2,'./probe')
    tests=replay(oracle())+harvest.suite(False)+Path('oracle/private.lsrk').read_text()
    from adapter.controls import audit
    audit(work,libs,rungs['2'])
    bands=index_source()
    geometry=harvest.suite(True)
    for name,content in [('suite',source+tests),('bands',bands+geometry),('zero_suite',zero+harvest.zero_suite()),('scroll_suite',source+harvest.scroll_suite())]:
        path=name+'.lsrk'
        (work/path).write_text(content)
        run(1,laser,'verify',path,'--lean')
        run(2,laser,'test',path,'--json','--pilot-fuel','200000000')
        count=rungs['2'][-1]['passed']
        assert count==content.count('pub fn test_cp_windows_')
        run(1,laser,'build',path,'--release','--lean','--target=wasm32','--wasm-ld-arg','-zstack-size=2097152','-o',name+'.wasm')
        assert int(run(2,'node',root/'oracle/wasm.js',name+'.wasm'))==count
        rungs['2'][-1].update(passed=count)
    if mode=='harvest': return
    for before,after in [
        ('if op==3: value=1','if op==3: value=2'),('roots[0]=saved','roots[0]=current'),
        ('let fast=distance>height','let fast=distance<height'), ('and first==0','and first!=0'),
        ('if payload==0','if payload!=0'),
        ('candidate==0','candidate==1'),('children.len-1-i','i'),('tag==0 and','tag==1 and'),
        ('if bytes>limit','if bytes>=limit'),('i<prefix','i<=prefix'),
        ('if state[0]>left','if state[0]>=left'),('path[parent.len]!=47','path[parent.len]==47'),
        ('n==rows.len/2','n>rows.len/2'),('if moved and subject','if moved or subject'),
        ('cp_windows_number(position+1)','cp_windows_number(position+2)'),('payload: 0x0e18','payload: 0x0e17'),
        ('if style and dirty.len==1','if style and dirty.len==2'),
        ('if b<body.len and style[s]==body[b]','if b<body.len and style[s]!=body[b]'),
        ('if handles_start and start','if handles_start and not start'),
        ('top>=offset+leading','top>offset+leading'),
        ('if needed<=slots: return 0\n\tvar compact','if needed<=slots: return 6\n\tvar compact')]:
        if before in ('if op==3: value=1','roots[0]=saved'):
            body,suite=zero,harvest.zero_suite()
        elif before.startswith(('let fast','and first')):
            body,suite=source,harvest.scroll_suite()
        elif before.startswith(('if needed','if payload')):
            body,suite=bands,geometry
        else:
            body,suite=source,tests
        assert body.count(before)==1,before
        (work/'fault.lsrk').write_text(body.replace(before,after)+suite)
        run(2,laser,'test','fault.lsrk','--json','--pilot-fuel','200000000',mutation=[before,after])

    if mode=='all':
        from adapter.integrate import execute
        execute(rust,work.parent,rungs['3'],work/'abi')

if __name__=='__main__':
    try: main()
    finally:
        if mode in ('all','replay'):
            out=Path('evidence.json') if mode=='all' else work/'replay.json'
            out.write_text(json.dumps(evidence,indent=2)+'\n')
