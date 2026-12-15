from pathlib import Path
import json,os,subprocess as sp,sys,re,shutil
from portable import root,rust,actor,name,work,display
copy=work/'workspace'
# A fresh copy prevents stale subjects and fixture changes from leaking in.
if copy.exists():
    shutil.rmtree(copy)
def skip(path,names):
    return [n for n in names if n=='.git' or (Path(path)==rust and n=='target')
            or (Path(path)/n).resolve() in work.parents]
shutil.copytree(rust,copy,symlinks=True,ignore=skip)
package='exact-data-actor-api' if actor else 'exact-explore'
dependent='exact-engine-js-carrier' if actor else 'exact-explore-engine'
rel='data/actor-api' if actor else 'explore'
os.environ['K_BINDINGS']=str(work/f'{name}.rs')
sp.run([sys.executable,root/'oracle/adapter/install.py'],cwd=copy,check=True)
(copy/rel/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native='+str(work)+'");println!("cargo:rustc-link-lib=static='+name+'");println!("cargo:rerun-if-changed='+str(work/'lib')+name+'.a");}')
stats={}
if actor:
    cmd=['cargo','build','--offline','--locked','-p','exact-cli','--bins']
    sp.run(cmd,cwd=copy,check=True)
    os.environ['EXACT_SESSION_TEST_PREBUILT']='1'
    stats['prebuild']=' '.join(cmd)
for pkg in [package,dependent]+(['exact-session-verify'] if actor else []):
    cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',pkg,'--','--test-threads=1']
    log=work/(pkg+'.log')
    with log.open('w') as f:
        res=sp.run(cmd,cwd=copy,stdout=f,stderr=sp.STDOUT)
    output=log.read_text()
    counts=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',output)
    record=dict(command=' '.join(cmd),passed=sum(int(x) for x,y,z in counts),failed=sum(int(y) for x,y,z in counts),ignored=sum(int(z) for x,y,z in counts),exit=res.returncode)
    if res.returncode:
        record['failures']=re.findall(r'^test (.*) \.\.\. FAILED',output,re.M)
        record['diagnostics']=[s[:440] for s in re.findall(r'panicked at ([^\n]+\n[^\n]+(?:\n  (?:left|right): [^\n]+)*)',output)]
        if not record['failures']: record['output']=output[-1500:]
    stats[pkg]=record
    print(pkg,record,flush=True)
if actor:
    sys.path.insert(0,str(root/'oracle'))
    from consumer import verify_consumer
    stats['s4_protocol_validate_scene']=verify_consumer(work,copy)
if not actor:
    cmd=[sys.executable,root/'oracle/model_tests.py']
    res=sp.run(cmd,text=True,capture_output=True)
    output=res.stdout+res.stderr
    counts=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',output)
    a,b,c=map(int,counts[0]) if counts else (0,0,0)
    record=dict(command='python3 oracle/model_tests.py',passed=a,failed=b,ignored=c,exit=res.returncode)
    if res.returncode or not a:
        record['output']=output[-1600:]
    else:
        log=(work/'model-tests.log').read_text()
        record['seeded_faults']=int(re.search(r'MUTANTS_FOUND (\d+)',log)[1])
        from cli_tests import compare
        stats['cli']=compare(rust,work,copy)
    stats['exact-model']=record
    print(stats,flush=True)
(work/'integration.json').write_text(display(json.dumps(stats)))
