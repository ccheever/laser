"""Named fault controls. Use fixed Rust vectors and stop at the first named refusal."""
import json,os,re,subprocess
from pathlib import Path
from cases import cases
from mutants import select
from receipts import current,digest
from results import validate
from source import joined

def command(path,group=None):
    laser=os.environ['LASER']
    wasm=path.with_suffix('.wasm')
    subprocess.run([laser,'build',path,'--target=wasm32','--lean','--release',
        '--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576','-o',wasm],
        check=True,stdout=subprocess.DEVNULL,timeout=120)
    p=subprocess.run(['node','oracle/wasm.mjs',wasm],text=True,capture_output=True,timeout=60)
    if p.returncode==0:
        assert int(p.stdout.split()[0])==len(re.findall(r'^pub fn test_sc_',path.read_text(),re.M))
        return None
    failed=re.search(r'Error: laser_(test_sc_\w+)',p.stderr)
    assert group and p.returncode==1 and failed and failed[1].startswith('test_sc_'+group+'_'),(group,p.stderr[-600:])
    return failed[1]

def native(path,group=None):
    p=subprocess.run([os.environ['LASER'],'test',path,'--json','--native-timeout-ms','3600000'],
        text=True,capture_output=True,timeout=240)
    assert p.returncode==int(group is not None),(group,p.stderr[-600:])
    return validate(path,p.stdout,group)['failed']

def controls(s):
    s.mkdir(exist_ok=True,parents=True)
    body=joined()
    replay='\n'.join(x.read_text() for x in sorted(Path('oracle').glob('*.lsrk')))
    tests=cases(Path('oracle/vectors.txt').read_text(),{})
    groups={}
    inputs=current()
    inputs['driver']=digest(Path(__file__).read_bytes())
    inputs['seeds']=digest(Path('oracle/mutations.tsv').read_bytes())
    lines=Path('oracle/mutations.tsv').read_text().splitlines()
    for line in lines:
        group,old,new=line.split('\t')
        if group not in groups: groups[group]=select(body+replay+tests.get(group,''),group)
        assert body.count(old)==groups[group].count(old)==1 and old!=new,old
    result=s/'controls.json'
    for saved in (result,Path('oracle/controls.json')):
        if not saved.exists() or os.environ.get('SCENARIO_FREEZE_SWEEP')=='1': continue
        data=json.loads(saved.read_text())
        if data['inputs']!=inputs: continue
        assert list(data['refused'])==lines and data['groups']==len(groups)
        for line,refusal in data['refused'].items():
            assert refusal['test'].startswith('test_sc_'+line.split('\t')[0]+'_')
            assert refusal['stage'] in ['wasm','native']
        print('Verified',len(lines),'named mutation receipts',flush=True)
        return data
    passed=set()
    refused={}
    path=s/'mutant.lsrk'
    for line in lines:
        group,old,new=line.split('\t')
        unit=groups[group]
        if group not in passed:
            path.write_text(unit)
            command(path)
            passed.add(group)
        path.write_text(unit.replace(old,new))
        test=command(path,group)
        stage='wasm'
        if not test:
            path.write_text(unit)
            native(path)
            path.write_text(unit.replace(old,new))
            test=next(n for n in native(path,group) if n.startswith('test_sc_'+group+'_'))
            stage='native'
        refused[line]=dict(stage=stage,test=test)
        print('refused',len(refused),test,stage,flush=True)
    data=dict(inputs=inputs,groups=len(groups),refused=refused)
    result.write_text(json.dumps(data,indent=2)+'\n')
    return data

if __name__=='__main__': controls(Path(os.environ['S'])/'named')
