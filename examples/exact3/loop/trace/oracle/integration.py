import os, shutil, re, subprocess
from pathlib import Path

def indexed(tree,dest):
    if dest.exists(): shutil.rmtree(dest)
    shutil.copytree(tree,dest,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    for args in (['init','-q'],['add','--force','--all']):
        subprocess.run(['git']+args,cwd=dest,check=True)

def test(tree,work,mode):
    dest=work/mode
    if mode=='stock': indexed(tree,dest)
    env=dict(os.environ,CARGO_TARGET_DIR=str(work/(mode+"-target")))
    developer=Path('/Applications/Xcode.app/Contents/Developer')
    if (developer/'usr/bin/simctl').exists():
        env.setdefault('DEVELOPER_DIR',str(developer))
    for path in ['src/checks/tests/apple_trace.rs','src/hourly/apple_trace_tests.rs','tests/apple_trace_refresh.rs']:
        assert (dest/'loop'/path).read_bytes()==(tree/'loop'/path).read_bytes()
    cmd=['cargo','test','--offline','--locked','-p','exact-loop','--no-fail-fast','--lib','--test','apple_trace_refresh','--','apple_trace','recorded_apple_writers','apple_simulator_calls','--test-threads=1']
    proc=subprocess.run(cmd,cwd=dest,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    log=proc.stdout
    (work/(mode+'.log')).write_text(log)
    print(log[-2700:])
    ok=re.findall(r'^test (\S+) \.\.\. (?:hourly:.*\n)?ok$',log,re.M)
    failed=re.findall(r'^test (\S+) \.\.\. FAILED$',log,re.M)
    assert ok and (proc.returncode==0 or failed)
    return dict(command=' '.join(cmd),passed=ok,failed=failed,exit=proc.returncode)
