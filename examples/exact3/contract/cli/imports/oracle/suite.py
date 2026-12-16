"""Run unmodified tests with the same target, filesystem and SDK for each arm."""
import json, re, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[2]/'oracle'))
from group_runner import work, repo, oracle, rust, evidence, run

def summarize(text):
    statuses = re.findall(r'^test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)',text,re.M)
    return dict(passed=sum(s=='ok' for _,s in statuses),ignored=sum(s=='ignored' for _,s in statuses),
                failures=sorted(n for n,s in statuses if s=='FAILED'))

def suite(stage):
    tree = work/'tree'
    if stage=='stock':
        run(3,'copy',['python3',repo.parent/'oracle/adapter/integrate.py','stock'])
        # The lead copies source mtimes and preserves the target between runs.
        # Cargo must discard any previous adapter for these private methods.
        for path in (tree/'contract/cli/src/sources').glob('*.rs'):
            if path.stem in {'entry_file','home','library','members','packages','helpers','refused','uses'}:
                path.touch()
    else:
        run(3,'install',['python3',oracle/'adapter/install.py'])
    fixtures=work.parent.parent/'contract-import-fixtures'
    fixtures.mkdir(exist_ok=True)
    command=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','-p','exact-agent-mcp','--','--test-threads=2']
    env={}
    if stage!='stock':
        env=dict(RUSTC_WRAPPER=str(repo.parent/'oracle/adapter/compiler.py'),CLI_WORK=str(work),
                 RUSTDOCFLAGS=f'-L dependency={work} --extern cli_k={work}/libcli_k.rlib')
    result=run(3,stage,command,cwd=tree,exits=(0,101),CARGO_TARGET_DIR=str(tree/'target'),
               TMPDIR=str(fixtures),CARGO_PROFILE_TEST_DEBUG='0',**env)
    split=re.split(r'^ +Running unittests src/lib.rs \(.*exact[-_]agent[-_]mcp',result,maxsplit=1,flags=re.M)
    if len(split)!=2: raise ValueError(result[-1700:])
    row=evidence['rungs']['3'][-1]
    row['contract']=summarize(split[0])
    row['dependent']=summarize(split[1])
    expected=set()
    for name in ['library_rules','members','use']:
        text=(rust/'contract/cli/tests/it'/(name+'.rs')).read_text()
        expected.update(('r#use' if name=='use' else name)+'::'+f for f in re.findall(r'(?m)^#\[test\]\s*fn (\w+)\(',text))
    passed=set(re.findall(r'^test (\S+)(?: - should panic)? \.\.\. ok$',result,re.M))
    row['assigned_passed']=sorted(expected & passed)
    row['missing']=sorted(expected-passed)
    if 'process didn' in result and 'stack overflow' in result:
        path=re.search(r'Running tests/it/main.rs \(([^)]+)\)',result)[1]
        resume(stage,result,row,tree/path)
    print(stage, row['contract']['passed'],len(row['contract']['failures']),row['dependent'],row['missing'])
    assert row['dependent']['passed'] and not row['dependent']['failures']
    return row

def resume(stage, result, row, binary):
    """After a test process abort, run every missing identity in a fresh process."""
    owner=work/'tree/contract/cli'
    fixtures=work.parent.parent/'contract-import-fixtures'
    env=dict(TMPDIR=str(fixtures),CARGO_MANIFEST_DIR=str(owner))
    text=run(3,stage+'_list',[binary,'--list'],cwd=owner,**env)
    tests=set(re.findall(r'^(\S+): test$',text,re.M))
    log=result.split('Running tests/it/main.rs (')[1].split('     Running ')[0]
    ran=set(re.findall(r'^test (\S+)(?: - should panic)? \.\.\. (?:ok|ignored|FAILED)',log,re.M))
    pending=tests-ran
    assert tests and ran
    row['it_total']=len(tests)
    row['it_interrupted']=len(pending)
    row['aborts']=[]
    step=0
    while pending:
        # The small-stack group can terminate its test binary mid-case.
        isolated=sorted(k for k in pending if k.startswith('stack_depth::'))
        names=isolated[:1] if isolated else sorted(pending)
        step+=1
        retry=run(3,stage+'_resume_'+str(step),
            [binary,'--test-threads=2','--exact',*names],cwd=owner,exits=(0,101,-6),**env)
        status=evidence['rungs']['3'][-1]['exit']
        finished=set(re.findall(r'^test (\S+)(?: - should panic)? \.\.\. (?:ok|ignored|FAILED)',retry,re.M))
        summary=summarize(retry)
        row['contract']['passed']+=summary['passed']
        row['contract']['ignored']+=summary['ignored']
        row['contract']['failures'].extend(summary['failures'])
        if status==-6 and len(names)==1:
            row['aborts'].append(names[0])
            finished.add(names[0])
        assert finished and finished<=pending, retry[-500:]
        pending-=finished
    row['contract']['failures'].sort()

if __name__=='__main__':
    suite(sys.argv[1])
    (work/(sys.argv[1]+'.json')).write_text(json.dumps(evidence['rungs']['3']))
