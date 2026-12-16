"""Use an isolated scratch folder for each K mutation replay."""
import join, re
import os, sys, tempfile, subprocess, shutil
from pathlib import Path
import replay

def body(name):
    extra=Path('oracle/bounds')/(name+'.lsrk')
    return unit(name)+(extra.read_text() if extra.exists() else '')

def unit(name):
    if name=='queue':
        return join.imports('\n'.join(Path(f+'.lsrk').read_text() for f in
            ('jobs','schedule','publish','queue','oracle/queue')))
    if name=='projection':
        return join.join(Path('projection.lsrk').read_text()+'\n'+Path('oracle/projection.lsrk').read_text())
    if name in ('batch','handoff','payload','execution','host','storage'):
        return join.imports(Path(name+'.lsrk').read_text()+'\n'+Path('oracle/'+name+'.lsrk').read_text())
    if name=='command':
        s='\n'.join(Path(f).read_text() for f in ('recipe.lsrk','output.lsrk','command.lsrk','oracle/command.lsrk'))
        return join.join(s.replace(', base_validate, base_find',''))
    if name=='publish':
        return '\n'.join(Path(f).read_text() for f in ('jobs.lsrk','publish.lsrk','oracle/publish.lsrk'))
    if name=='graph':
        return Path('graph.lsrk').read_text()+'\n'+Path('oracle/graph.lsrk').read_text()
    if name=='watch':
        inputs=Path('inputs.lsrk').read_text()
        start=inputs.index('@export_abi\npub fn at_catalogue_snapshot')
        end=inputs.index('@export_abi',start+1)
        return join.imports(inputs[start:end]+'\n'+'\n'.join(Path(f).read_text() for f in ('loader.lsrk','watch.lsrk','oracle/watch.lsrk')))
    if name=='stream':
        text=Path('vendor/base/digest.lsrk').read_text()+'\n'+Path('stream.lsrk').read_text()+'\n'+''.join(replay.streams())
        return re.sub(r'^(?:  )+',lambda m:'\t'*(len(m[0])//2),text,flags=re.M)
    files={'jobs':['jobs'],'schedule':['jobs','schedule'],'recipe':['recipe'],'archive':['recipe','archive'],'output':['recipe','output'],'inputs':['recipe','output','inputs'],'keys':['keys'],'loader':['loader'],'scope':['recipe','loader','scope'],'cargo_config':['recipe','cargo_config']}[name]
    kinds={'jobs':[], 'schedule':['cargo'],'recipe':['literal','target'],'archive':['recipe','archive','flags'],'output':['command','output'],'inputs':['sources','env','bypass'],'keys':['key','composite'],'loader':['loader'],'scope':['scope'],'cargo_config':['config']}[name]
    s='\n'.join(Path(f+'.lsrk').read_text() for f in files)
    if name=='output': s=s.replace(', base_validate, base_find','')
    if name=="loader": s+="\n"+Path("oracle/loader.lsrk").read_text()
    if name=="scope": s+="\n"+Path("oracle/scope.lsrk").read_text()
    if name=="cargo_config": s+="\n"+Path("oracle/config.lsrk").read_text()
    if name=='schedule': s+='\n'+Path('oracle/schedule_bounds.lsrk').read_text()
    if name=='jobs':
        for i,line in enumerate(Path('oracle/jobs.tsv').read_text().splitlines()):
            cores,v,n=line.split('\t')
            s+=f'\npub fn test_job_{i}() -> bool:\n\treturn at_catalogue_jobs(cores: {cores},value: b"{v}")=={n}\n'
    if name in ('recipe','archive'): s+=Path('oracle/'+name+'.lsrk').read_text()
    if name in ('inputs','schedule','recipe'):
        tests=Path('oracle/state.lsrk').read_text()
        cut=tests.index('pub fn test_ci_snapshot')
        for body in tests.split('pub fn ')[1:]:
            label=body.split('(')[0]
            if label in dict(inputs=['test_ci_snapshot'],schedule=['test_ci_queue','test_ci_refusal','test_ci_stable'],recipe=['test_ci_path_boundary'])[name]: s+='\npub fn '+body
    for test in replay.cases():
        if any(test.startswith('pub fn test_ci_'+kind+'_') for kind in kinds): s+='\n'+test
    return join.join(s)

if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['W']) as temp:
        p=Path(temp)
        for f in Path('vendor/base').rglob('*.lsrk'): shutil.copyfile(f,p/f.name)
        if sys.argv[1] in ("batch","handoff","watch","payload","execution","host","storage","projection","queue"): join.stage(p)
        s=body(sys.argv[1])
        (p/'probe.lsrk').write_text(s)
        if os.environ.get('AT_SDKROOT'): os.environ['SDKROOT']=os.environ['AT_SDKROOT']
        if '--fast' in sys.argv:
            portable=s.replace("pub fn test_", "@export_abi\npub fn test_")
            (p/'portable.lsrk').write_text(portable)
            subprocess.run([os.environ['LASER'],'build','portable.lsrk','--lean','--release',
                            '--target=wasm32','-o','portable.wasm'],cwd=p,check=True)
            sys.exit(subprocess.run(['node',Path('oracle/wasm.js').resolve(),
                                     str(s.count('pub fn test_'))],cwd=p).returncode)
        result=subprocess.run([os.environ['LASER'],'test','probe.lsrk','--native-timeout-ms','3600000'],cwd=p)
        if sys.argv[1] in ('watch','publish','batch','handoff') and result.returncode==0:
            # Check real editable ABI loans as well as the native replay.
            subprocess.run([os.environ['LASER'],'build','probe.lsrk','--release','--lean','--static-lib','libprobe.a','--emit-abi','abi'],cwd=p,check=True)
            shutil.copyfile(p/'abi/probe.rs',p/'abi/catalogue.rs')
            test=Path('oracle/watch_compare.rs').resolve()
            if sys.argv[1]=='publish':
                test=p/'receipts.rs'
                test.write_text('mod ci { include!("abi/catalogue.rs"); }\n'+Path('oracle/receipts.rs').read_text()+'\nfn main(){receipts()}')
            cfg=[]
            if sys.argv[1] in ('batch','handoff'):
                cfg=['--cfg',sys.argv[1]]
                test=Path('oracle/loans.rs').resolve()
            subprocess.run(['rustc','--edition=2021','-O',*cfg,test,'-L',p,'-lstatic=probe','-o','watch_compare'],cwd=p,env=dict(os.environ,W=str(p)),check=True)
            result=subprocess.run([p/'watch_compare'],cwd=p)
        sys.exit(result.returncode)
