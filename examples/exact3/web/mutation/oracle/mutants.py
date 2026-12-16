"""Replay the pinned vectors in each single-fault copy."""
import json,csv,os,sys,subprocess,shutil
from pathlib import Path
work=Path(os.environ['TMPDIR'])
def plan_view(unit,directory,base=Path('../shared')):
    import re
    view=directory/'plan_view.lsrk'
    target=(base/view.name).resolve(strict=True)
    if view.is_symlink() or not view.exists() or not view.samefile(target):
        view.unlink(missing_ok=True)
        os.link(target,view)
    header=re.findall(r'(?m)^from "plan_view.lsrk" import .*\n',unit)
    symbols=[name for row in header for name in row.strip().split(' import ')[1].split(', ')]
    imports='from "plan_view.lsrk" import '+', '.join(dict.fromkeys(symbols))+'\n'
    return imports+re.sub(r'(?m)^from .* import .*\n','',unit)

if os.environ.get('KMUTATE_ROOT'):
    import re
    root=Path(os.environ['MUTATION_STAGE'])
    sys.stderr=(root/'runner.log').open('a')
    unit='\n'.join(Path(p).read_text() for p in (Path('order').read_text()+Path('oracle/saves/order').read_text()).splitlines())
    unit=plan_view(unit,Path('.'),root)
    unit='from "types.lsrk" import WebTransport, WebSpan\n'+unit
    unit=re.sub(r'(?m)^(?:  )+',lambda m:'\t'*(len(m[0])//2),unit)
    shutil.copy(root/'types.lsrk','types.lsrk')
    test=Path('fault.lsrk')
    test.write_text(unit+(root/'tests.inc').read_text())
    result=subprocess.run([os.environ['LASER'],'test',test,'--pilot-fuel','200000000',
        '--native-timeout-ms','3600000','--json'],capture_output=True,text=True)
    data=json.loads(result.stdout)
    entry,=data['entries']
    assert Path(entry['path']).resolve()==test.resolve()
    assert entry['status'] in ('complete','rejected'),entry.get('error')
    if entry['status']=='complete':
        import test_report
        test_report.complete(data,test,data['failed'])
        assert data['passed']+data['failed']==test.read_text().count('pub fn test_')
    else:
        assert result.returncode and entry.get('error')
    assert bool(result.returncode)==(not data['ok'])
    with (root/'trials.jsonl').open('a') as log:
        print(json.dumps([entry['status'],data['passed'],data['failed'],(entry.get('error') or '')[:200]]),file=log)
    sys.exit(result.returncode)

def audit(source,cases,limit):
    root=work/os.environ.get('AUDIT_ROOT','audit')
    root.mkdir(exist_ok=True)
    import resume
    inputs=resume.fingerprint(source,cases,['../types.lsrk','../shared/plan_view.lsrk','order','oracle/saves/order','oracle/mutants.py'])
    inputs.update(limit=limit)
    (root/'stamp.json').unlink(missing_ok=True)
    os.environ['MUTATION_STAGE']=str(root)
    plan_view('',root)
    shutil.copy('../types.lsrk',root)
    sanitizer=source[source.index('\nfn web_sanitize_append'):]
    (root/'tests.inc').write_text(sanitizer+'\n'+cases)
    data={}
    for path in map(Path,(Path('order').read_text()+Path('oracle/saves/order').read_text()).splitlines()):
        if path.parts[0]=='vendor' or 'fn ' not in path.read_text(): continue
        if os.environ.get('AUDIT_ONLY') and path.stem not in os.environ['AUDIT_ONLY'].split(','): continue
        result=root/(path.stem+'.tsv')
        result.unlink(missing_ok=True)
        args=['kmutate',str(path),'--root','.','--seed','1','--max',str(limit),'--out',str(result),
              '--run','python3 -B oracle/mutants.py']
        print(' '.join(args),flush=True)
        trials=root/'trials.jsonl'
        trials.write_text('')
        rc=subprocess.run(args).returncode
        if not result.exists(): raise RuntimeError((args,rc))
        data[path.name]=result.read_text()
        sampled=list(csv.DictReader(data[path.name].splitlines(),delimiter='\t'))
        checked=list(map(json.loads,trials.read_text().splitlines()))
        assert len(checked)==1+len(sampled) and checked[0][:3]==['complete',cases.count('pub fn test_'),0],(path,checked)
        assert sum(r[0]=='complete' and r[2]==0 for r in checked)==1+sum(r['result']=='SURVIVED' for r in sampled)
        (root/(path.stem+'.json')).write_text(json.dumps(checked))
    if not os.environ.get('AUDIT_ONLY'): resume.seal(root,inputs)
    return data
