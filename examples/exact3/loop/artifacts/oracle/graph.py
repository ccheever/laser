"""Probe the lead's source assembly with the two requested import changes."""
import json, os, shutil, subprocess, sys, tempfile
from pathlib import Path

os.chdir('..')
sys.path.insert(0,str(Path('oracle').resolve()))
import joined

def run(folder,args):
    p=subprocess.run([os.environ['LASER'],*args,'--json'],cwd=folder,capture_output=True,text=True)
    if p.returncode:
        print(p.stdout[:1600],p.stderr[:800])
        p.check_returncode()
    result=json.loads(p.stdout)
    assert result['ok']
    return result

def graph():
    with tempfile.TemporaryDirectory() as tmp:
        folder=Path(tmp)
        shutil.copy('types.lsrk',folder)
        for f in Path('shared').glob('*.lsrk'):
            if not f.stem.endswith('_test'):
                shutil.copy(f,folder)
        for n in ['fields','number','text']:
            shutil.copy(Path('vendor/base',n+'.lsrk'),folder)
        joined.base_module(folder)
        hooks={}
        for row in joined.inventory():
            name=row['group']
            files=joined.sources(name)
            if files:
                hooks[name]=joined.group_source(folder,name,files)
        assert 'process' in hooks and 'artifacts' in hooks
        # process already joins the identical snapshot JSON implementations.
        for f in ['radix.lsrk','pull.lsrk','json.lsrk']:
            assert (Path('artifacts/vendor/base')/f).read_bytes()==(Path('process/vendor/base')/f).read_bytes()
        process=folder/'process.lsrk'
        process.write_text(process.read_text().replace('from "fields.lsrk" import BaseJsonStep','from "base.lsrk" import BaseJsonStep'))
        module=folder/'artifacts.lsrk'
        s=module.read_text()
        for f in ['pull','json']:
            s=s.replace(f'from "{f}.lsrk" import ', 'from "process.lsrk" import ')
        module.write_text(s)
        shutil.copy('artifacts/vendor/base/digest.lsrk',folder)
        report=dict(groups=list(hooks),**joined.probe(folder,hooks))
        for target,args in [('native',['--static-lib','libcombined.a']),('wasm',['--target=wasm32','-o','loop.wasm'])]:
            cmd=['build','combined.lsrk','--release','--lean',*args]
            result=run(folder,cmd)
            assert result['verification_mode']=='lean4'
            report[target]=dict(command='laser '+' '.join(cmd),approved=result['lean_approved'],residual=result['lean_total']-result['lean_approved'])
        result=run(folder,['test','combined.lsrk'])
        assert result['passed'] and result['entry_errors']==0 and len(result['arms'])==3
        assert [e['status'] for e in result['entries']]==['complete']
        report['three_arm']=result['passed']
        subprocess.run(['node','oracle/records.js',folder/'loop.wasm'],check=True,stdout=sys.stderr)
        return report

if __name__=='__main__':
    print(json.dumps(graph(),indent=2))
