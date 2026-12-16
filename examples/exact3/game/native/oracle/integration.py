"""Collect actual Cargo output and per-thread native entries, including failures."""
from results import evidence
import json
import os
import re
import subprocess
from pathlib import Path
from trace import save

packages=('exact-game-native','exact-game-native-sound','exact-game-guide')

def command(package):
    return ['cargo','test','--offline','--locked','--no-fail-fast','-p',package]

def test(package,game,trace,target):
    trace.mkdir()
    log=target/(package+'.log')
    print('testing',package,flush=True)
    env=dict(os.environ,GN_TRACE=str(trace),RUST_TEST_THREADS='1')
    with log.open('w') as stream:
        result=subprocess.run(command(package),env=env,cwd=game,text=True,stdout=stream,stderr=subprocess.STDOUT)
    return log,result.returncode

def record(proof,root,work,target,observed):
    assert tuple(observed)==packages
    results={}
    paths=[]
    for name,(log,code,directory) in observed.items():
        paths.append(directory)
        report=log.read_text().replace(str(root),'$OVERLAY').replace(str(work),'$WORK').replace(str(target),'$CARGO_TARGET_DIR')
        (target/(name+'.log')).write_text(report)
        totals=re.findall(r'test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;',report)
        stats={k:sum(map(int,nums)) for k,nums in zip(['passed','failed','ignored'],zip(*totals))}
        stats['entries']=sorted(p.name for p in directory.glob('gn_*'))
        stats['exit']=code
        if code or not stats.get('passed'):
            stats['output']=report[-4000:]
        results[name]=stats
        print(name,code,stats.get('passed',0),'passed',stats.get('failed',0),'failed',stats.get('ignored',0),'ignored',flush=True)
    proof['trace_rows']=save(paths)
    proof['rung3']=dict(commands=['RUST_TEST_THREADS=1 '+' '.join(command(p)) for p in packages],
        packages=results,scope='Only the installed bodies in oracle/scope.tsv, with native and guide as the required pair')
    evidence.write_text(json.dumps(proof,indent=2)+'\n')
    return all(not s['exit'] and s.get('passed') and s['entries'] for s in results.values())

def stock_failures(proof,game,target):
    def failures(report):
        return set(re.findall(r'^test (.+) \.\.\. FAILED$',report,re.M))
    comparisons={}
    for name,result in proof['rung3']['packages'].items():
        if not result['exit']: continue
        adapted=failures((target/(name+'.log')).read_text())
        stock=target/(name+'.stock.log')
        with stock.open('w') as out:
            status=subprocess.run(command(name),cwd=game,env=dict(os.environ,RUST_TEST_THREADS='1'),
                                  stdout=out,stderr=subprocess.STDOUT).returncode
        control=failures(stock.read_text())
        comparisons[name]=dict(command=' '.join(command(name)),exit=status,stock=sorted(control),
                               adapted=sorted(adapted),new=sorted(adapted-control))
        print(name,comparisons[name],flush=True)
    return comparisons
