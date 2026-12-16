"""Stage the published sibling modules exactly as a consumer would."""
import csv, hashlib, json, os, re, shlex, shutil, subprocess, sys
from pathlib import Path

groups=('product','boot','check')

def stage(root, work):
    path=work/'peers'
    path.mkdir(parents=True,exist_ok=True)
    shared=root/'shared'
    files=[root/'vendor/engine/core-plan/types.lsrk',root/'oracle/wasm.js',
           *shared.glob('*.lsrk'),*(shared/'vendor').glob('*.lsrk'),
           *(shared/'tests').glob('*.lsrk'),shared/'tests/check_fault.py']
    assert len({s.name for s in files})==len(files)
    for src in files:
        shutil.copyfile(src,path/src.name)
    return path

def fingerprint(path, name):
    pin=os.environ.get('K_PIN') or os.environ['LASER_PIN']
    h=hashlib.sha256((pin+' '+name).encode())
    # Every module can be imported by the complete fallback.
    for src in sorted([*path.glob('*.lsrk'),path/'wasm.js',path/'check_fault.py']):
        if src.name=='peer_api.lsrk': continue  # Native ABI only, outside the frozen suites.
        h.update(src.name.encode()+b'\0'+hashlib.sha256(src.read_bytes()).digest())
    return h.hexdigest()

def sweep(root,work,name):
    path=stage(root,work)
    pin=os.environ.get('K_PIN') or os.environ['LASER_PIN']
    assert 'git='+pin in subprocess.check_output([os.environ['LASER'],'--version'],text=True).split()
    source='cl_'+name+'.lsrk'
    output=work/(name+'.tsv')
    before=fingerprint(path,name)
    cmd=['kmutate',source,'--root','.','--jobs','2','--max','40','--seed','1',
         '--fast','python3 check_fault.py '+name,'--run','python3 check_fault.py','--out',str(output)]
    output.unlink(missing_ok=True)
    rc=subprocess.run(cmd,cwd=path).returncode
    assert before==fingerprint(path,name)
    cases=list(csv.DictReader(output.open(),delimiter='\t'))
    assert cases and rc==int(any(r['result']!='refused' for r in cases))
    for case in cases:
        assert case['result'] in ('refused','SURVIVED') and case['file']==source
        del case['seconds']
    evidence=dict(compiler=pin,inputs=before,command=shlex.join(cmd).replace(str(work),'$WORK'),
                  seeded=len(cases),refused=sum(r['result']=='refused' for r in cases),cases=cases)
    (work/(name+'.json')).write_text(json.dumps(evidence,indent=2)+'\n')

def build(root,work,run,rung,audited):
    path=stage(root,work)
    shutil.copyfile(root/'oracle/peer_api.lsrk',path/'peer_api.lsrk')
    run(rung,os.environ['LASER'],'build','peer_api.lsrk','--release','--lean',
        '--emit-abi','../abi','--static-lib','../abi/libpeer.a',cwd=path,scope='core-link shared modules')
    text=(work/'abi/peer_api.rs').read_text()
    if audited:
        from challenge import instrument
        text=instrument(text).replace('crate::','crate::peer::')
    return '\npub mod peer {\n'+text+'\n}\n'

def verify(root,path):
    pin=os.environ.get('K_PIN') or os.environ['LASER_PIN']
    source=root/'shared'
    notes=list(csv.DictReader((source/'mutation-survivors.tsv').open(),delimiter='\t'))
    key=lambda row:tuple(row[k] for k in ('file','line','was','became'))
    explained={key(row) for row in notes if row['reason'].strip()}
    ledger=json.loads((source/'mutations.json').read_text())
    assert set(ledger)==set(groups)
    survivors=set()
    for name,item in ledger.items():
        assert item['compiler']==pin and item['inputs']==fingerprint(path,name), 'stale shared sweep: '+name
        cases=item['cases']
        assert 0<len(cases)==item['seeded']<=40
        assert item['refused']==sum(row['result']=='refused' for row in cases)
        assert item['results_sha256']==hashlib.sha256(json.dumps(cases,sort_keys=True).encode()).hexdigest()
        file='cl_'+name+'.lsrk'
        lines=(path/file).read_text().splitlines()
        for row in cases:
            assert row['file']==file and row['result'] in ('refused','SURVIVED')
            assert lines[int(row['line'])-1].strip()==row['source'].strip()
            if row['result']=='SURVIVED': survivors.add(key(row))
    assert survivors==explained,(survivors-explained,explained-survivors)
    return {name:{k:v for k,v in item.items() if k!='cases'} for name,item in ledger.items()}

def tests(root,work,run,evidence):
    path=stage(root,work)
    laser=os.environ['LASER']
    evidence['shared_mutations']=verify(root,path)
    for name in groups:
        test=name+'_tests.lsrk'
        count=(path/test).read_text().count('pub fn test_cl_')
        run(2,laser,'test',test,cwd=path,scope='shared '+name)
        assert evidence['rungs']['2'][-1]['passed']==count>0
        wasm=name+'.wasm'
        run(1,laser,'build',test,'--release','--lean','--target=wasm32','-o',wasm,cwd=path,scope='shared '+name)
        run(2,'node','wasm.js',wasm,str(count),cwd=path,scope='shared '+name)
        assert evidence['rungs']['2'][-1]['passed']==count
    run(2,'rustc','--edition=2021','@deps','-Ldependency=abi','--extern=cl_mixed=libcl_mixed.rlib',
        '--extern=cl_abi=abi/libcl_abi.rlib',root/'oracle/peer_check.rs','-o','peer-check')
    report=run(2,'./peer-check')
    print(report,end='')
    evidence['rungs']['2'][-1].update({k:int(v) for k,v in re.findall(r'(peer_\w+)=(\d+)',report)})
    run(2,'./peer-check','--discard',skip_probe=True)

def collect(root,work):
    ledger={}
    for name in groups:
        item=json.loads((work/(name+'.json')).read_text())
        item['results_sha256']=hashlib.sha256(json.dumps(item['cases'],sort_keys=True).encode()).hexdigest()
        ledger[name]=item
    (root/'shared/mutations.json').write_text(json.dumps(ledger,indent=2)+'\n')
    verify(root,stage(root,work))

if __name__=='__main__':
    root=Path.cwd()
    work=Path(os.environ['CARGO_TARGET_DIR'])/'cl_shared_sweep'
    work.mkdir(parents=True,exist_ok=True)
    if sys.argv[1:]==['collect']:
        collect(root,work)
    elif sys.argv[1:]==['test']:
        path=stage(root,work)
        print(verify(root,path),flush=True)
        subprocess.run([sys.executable,'check_fault.py'],cwd=path,check=True)
    else:
        for name in sys.argv[1:] or groups:
            if name not in groups: raise SystemExit('unknown shared group '+name)
            sweep(root,work,name)
