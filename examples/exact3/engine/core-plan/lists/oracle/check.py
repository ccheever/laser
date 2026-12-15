import os, sys, re, json, shutil, subprocess, shlex, resource
from pathlib import Path
from source import source
from replay import suite
sys.path.append(str(Path('../oracle').resolve()))
from pins import pins

root=Path.cwd()
laser=Path(os.environ['LASER']).resolve()
rust=Path(os.environ['RUST_TREE']).resolve()
work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'lists'
work.mkdir(exist_ok=True,parents=True)
os.environ['TMPDIR']=str(work)
evidence=dict(**pins(rust,laser),rungs={'1':[],'2':[],'3':[]})
assert evidence['compiler']==os.environ['K_PIN']

def run(r,*args,refuse=False,**fields):
    cmd=shlex.join(list(map(str,args))).replace(str(laser),'$LASER').replace(str(root),'$PORT')
    result=subprocess.run(args,cwd=work,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    log=result.stdout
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

def margins():
    c=rust/'engine/core-plan'
    inputs=sorted({s for f in c.rglob('*.rs') for s in re.findall('reach-margin="([^"]*)"',f.read_text().replace(chr(92)+'"', '"'))})
    assert inputs
    (work/'inputs').write_text('\n'.join(inputs)+'\n')
    (work/'original.rs').write_bytes((c/'src/lists/margin.rs').read_bytes()+Path('oracle/words.rs').read_bytes())
    shutil.copy('oracle/margin.rs',work)
    run(2,'rustc','--edition=2021','-O','margin.rs','-L','abi','-lstatic=cplists')
    if 'bench' in sys.argv:
        pairs=[]
        for i in range(7):
            row={}
            for arm in (['rust','k'] if i%2==0 else ['k','rust']):
                code='import subprocess,resource;print(subprocess.check_output(["./margin","'+arm+'"],text=True).strip(),resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)'
                ns,checksum,count,rss=map(int,subprocess.check_output([sys.executable,'-c',code],cwd=work).split())
                row[arm]=dict(ns=ns,checksum=checksum,calls=count,ru_maxrss=rss)
            assert row['rust']['checksum']==row['k']['checksum']
            print(row,flush=True)
            pairs.append(row)
        Path('baseline.json').write_text(json.dumps(dict(workload='margin parse and resolve',pairs=pairs,**pins(rust,laser)),indent=2)+'\n')
        return
    rows=run(2,'./margin','vectors',fixtures=inputs)
    assert rows==Path('oracle/margin.tsv').read_text()
    n,rejected=map(int,run(2,'./margin','generated').split())
    assert n>=1000000 and 0<rejected<n
    evidence['rungs']['2'][-1].update(compared=n,rejected=rejected)

def main():
    for path in Path('vendor/base/006').rglob('*.lsrk'):
        assert path.read_bytes()==(Path('../../../base/snapshot/006')/path.name).read_bytes()
        print(path,'snapshot 006')
    src=source()
    (work/'lists.lsrk').write_text(src)
    run(1,laser,'build','lists.lsrk','--release','--lean','--emit-abi','abi','--static-lib','abi/libcplists.a')
    margins()
    if 'bench' in sys.argv: return
    tests=src+suite()
    total=tests.count('pub fn test_cp_')
    (work/'suite.lsrk').write_text(tests)
    run(1,laser,'verify','suite.lsrk','--lean')
    run(2,laser,'test','suite.lsrk',margin_vectors=len(Path('oracle/margin.tsv').read_text().splitlines()))
    assert evidence['rungs']['2'][-1]['passed']==total
    run(1,laser,'build','suite.lsrk','--release','--lean','--target=wasm32','-o','suite.wasm')
    assert run(2,'node',root/'oracle/wasm.js','suite.wasm',passed=total).strip()==f'{total} tests passed'
    (work/'fault.lsrk').write_text(tests.replace('parts==2','parts==3'))
    run(2,laser,'test','fault.lsrk',refuse=True,mutation='accept third length')

try:
    main()
finally:
    if 'bench' not in sys.argv:
        Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
