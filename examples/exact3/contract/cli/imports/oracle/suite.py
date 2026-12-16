"""Run unmodified tests with the same target, filesystem and SDK for each arm."""
import json, os, re, subprocess, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[2]/'oracle'))
from group_runner import work, repo, oracle, rust, evidence, run

def summarize(text):
    statuses = re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)',text,re.M)
    return dict(passed=sum(s=='ok' for _,s in statuses),ignored=sum(s=='ignored' for _,s in statuses),
                failures=sorted(n for n,s in statuses if s=='FAILED'))

def suite(stage):
    tree = work/'tree'
    if stage=='stock':
        run(3,'copy',['python3',repo.parent/'oracle/adapter/integrate.py','stock'])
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
    passed=set(re.findall(r'^test (\S+) \.\.\. ok$',result,re.M))
    row['assigned_passed']=sorted(expected & passed)
    row['missing']=sorted(expected-passed)
    print(stage, row['contract']['passed'],len(row['contract']['failures']),row['dependent'],row['missing'])
    assert row['dependent']['passed'] and not row['dependent']['failures']
    return row

if __name__=='__main__':
    suite(sys.argv[1])
    (work/(sys.argv[1]+'.json')).write_text(json.dumps(evidence['rungs']['3']))
