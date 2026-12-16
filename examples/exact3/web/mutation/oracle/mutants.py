"""Replay the pinned vectors in each single-fault copy."""
import json,csv,os,sys,subprocess,shutil,re
import resume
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
    stage=sys.argv[1]
    test.write_text(unit+(root/(stage+'.inc')).read_text())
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
        print(json.dumps([Path.cwd().name,stage,entry['status'],data['passed'],data['failed'],
            re.sub(r'/.*?/fault.lsrk:', 'fault.lsrk:',entry.get('error') or '')[:200]]),file=log)
    sys.exit(result.returncode)

def split_cases(cases):
    tests=re.findall(r'(?m)^pub fn test_\w+\(\) -> bool:\n(?:\t.*\n)+',cases+'\n')
    constants=dict(re.findall(r'(?m)^(const (WEB_MUTATION_TEST_\d+): .*)$',cases))
    assert len(tests)==cases.count('pub fn test_')
    return tests,{name:line for line,name in constants.items()}

def select(path,source,tests,constants):
    # Include indirect callers (e.g. guard_gates through patch to splice).
    functions=re.findall(r'(?m)^(?:pub )?fn (\w+)\(.*\n((?:\t.*\n)+)',source+'\n')
    names=set(re.findall(r'(?m)^(?:pub )?fn (\w+)\(',path.read_text()))
    calls=lambda text:set(re.findall(r'\b(web_mutation_\w+)\(',text))
    graph={name:calls(body) for name,body in functions}
    while True:
        more={f for f,deps in graph.items() if names & deps}-names
        if not more:break
        names.update(more)
    chosen=[t for t in tests if calls(t)&names]
    assert chosen,path
    def material(rows):
        text='\n'.join(rows)
        used=sorted(set(re.findall(r'\bWEB_MUTATION_TEST_\d+\b',text)))
        return '\n'.join([constants[key] for key in used]+[text])
    small=[t for t in chosen if len(t)<12000 and all(len(constants[k])<4096
            for k in re.findall(r'\bWEB_MUTATION_TEST_\d+\b',t))]
    return material(small or chosen[:1]),material(chosen)

def validate(rows,checks,sizes):
    trials={(trial,stage):(status,passed,failed) for trial,stage,status,passed,failed,_ in checks}
    assert len(trials)==len(checks)
    for name,stage in [('base','all'),('base-fast','fast')]:
        assert trials.pop((name,stage))==('complete',sizes[stage],0)
    refusals=0
    for i in range(len(rows)):
        name='m'+str(i)
        for stage in ('fast','all'):
            status,passed,failed=trials.pop((name,stage))
            if status=='rejected':
                refusals+=1
                break
            assert status=='complete' and passed+failed==sizes[stage]
            if failed:
                refusals+=1
                break
    assert not trials and refusals==sum(r['result']=='refused' for r in rows)
    assert all(r['result'] in ('refused','SURVIVED') for r in rows)

def audit(source,cases,limit):
    assert 0<limit<=40
    root=work/'audit'
    root.mkdir(exist_ok=True)
    os.environ['MUTATION_STAGE']=str(root)
    plan_view('',root)
    shutil.copy('../types.lsrk',root)
    helpers=source[source.index('\nfn web_sanitize_append'):]+'\n'
    stamp=resume.fingerprint(source,limit)
    saved=Path('oracle/sweeps.json')
    cache=root/'sweeps.json'
    prior=resume.load(saved,stamp)
    prior.update(resume.load(cache,stamp))
    tests,constants=split_cases(cases)
    data={}
    rerun=[]
    order=Path('order').read_text()+Path('oracle/saves/order').read_text()
    for path in map(Path,order.splitlines()):
        if path.parts[0]=='vendor' or 'fn ' not in path.read_text(): continue
        fast,full=select(path,source,tests,constants)
        stages={'fast':fast,'all':full}
        sizes={k:v.count('pub fn test_') for k,v in stages.items()}
        inputs=dict(file=resume.digest(path.read_bytes()),sizes=sizes,
            vectors={k:resume.digest(v.encode()) for k,v in stages.items()})
        result=root/(path.stem+'.tsv')
        key=str(path)
        entry=prior.get(key)
        if resume.matches(entry,inputs):
            result.write_text(entry['tsv'])
        else:
            rerun.append(key)
            for name,body in stages.items():(root/(name+'.inc')).write_text(helpers+body)
            result.unlink(missing_ok=True)
            args=['kmutate',key,'--root','.','--jobs','2','--seed','1','--max',str(limit),'--out',str(result),
                  '--fast','python3 -B oracle/mutants.py fast','--run','python3 -B oracle/mutants.py all']
            print(' '.join(args),sizes,flush=True)
            trials=root/'trials.jsonl'
            trials.write_text('')
            rc=subprocess.run(args).returncode
            if not result.exists() or rc not in (0,1):raise RuntimeError((args,rc))
            checks=list(map(json.loads,trials.read_text().splitlines()))
            tsv=result.read_text()
            entry=dict(inputs=inputs,checks=checks,tsv=tsv,
                hash=resume.digest(json.dumps([tsv,checks],sort_keys=True).encode()))
            assert inputs['file']==resume.digest(path.read_bytes())
        rows=list(csv.DictReader(entry['tsv'].splitlines(),delimiter='\t'))
        assert len(rows)==limit and all(r['file']==key for r in rows)
        validate(rows,entry['checks'],sizes)
        data[key]=entry
        if key in rerun:
            prior[key]=entry
            resume.atomic(cache,dict(inputs=stamp,samples=prior))
    assert resume.fingerprint(source,limit)==stamp
    if limit==5:
        import summary
        summary.sample(work)
        if rerun or not saved.exists():resume.atomic(saved,dict(inputs=stamp,samples=data))
    print('mutation samples',len(data),'new',rerun,flush=True)
    return dict(reused=not rerun,extra_sweeps=rerun,pin=stamp['k'],inputs=stamp,
        samples={k:dict(v['inputs'],result=v['hash']) for k,v in data.items()})
