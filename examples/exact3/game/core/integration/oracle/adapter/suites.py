from collections import Counter
from pathlib import Path
import json
import os
import re
import subprocess
from .overlay import stage

packages = ['-p','exact-game-core','-p','exact-game-drift']
base = ['cargo','test','--offline','--locked']
runs = {
    'development': [*packages, '--no-fail-fast'],
    'release': ['--release', '-p','exact-game-core','--lib'],
    'lists': ['--release', '-p','exact-game-core','--test','suite','measure_lists::','--','--ignored','--nocapture']
}


def read(log):
    text = log.read_text()
    # Substituting the macro shifts only the private Readme item's rustdoc line.
    text = re.sub(r'Readme \(line \d+\)', 'Readme', text)
    tests = Counter(re.findall(r'^test (.*?) \.\.\. (ok|FAILED|ignored)', text, re.M))
    counts = Counter()
    for (name,status),n in tests.items():
        counts[status]+=n
    totals = re.findall(r'test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;',text)
    assert totals and [counts[s] for s in ['ok','FAILED','ignored']]==[sum(map(int,x)) for x in zip(*totals)],log
    return tests


def execute(game, env, log, args):
    with log.open('w') as stream:
        rc = subprocess.call([*base,*args],cwd=game,env=env,stdout=stream,stderr=subprocess.STDOUT)
    if rc:
        print(log, log.read_text()[-1000:],flush=True)
    cases=read(log)
    failed = [name for name,status in cases if status=='FAILED']
    if rc:
        assert rc==101 and failed==['every_test_file_is_registered'], log
        assert 'run the registration check with the workspace\'s Bun: Os { code: 2, kind: NotFound' in log.read_text()
    else:
        assert not failed
    return cases


def compare(work):
    result={}
    for name,args in runs.items():
        a,b=[read(work/f'{kind}-{name}.log') for kind in ['stock','adapter']]
        assert a==b,(a-b,b-a)
        counts=Counter()
        for (case,status),n in a.items():
            counts[status]+=n
        result[name]=dict(command=' '.join([*base,*args]), counts=dict(counts),
                          failures=[case for case,status in a if status=='FAILED'])
        if name=='development':
            result[name]['slice']=sum(n for (case,status),n in a.items() if case.startswith('slice::') and status=='ok')
            result[name]['root_docs']=sum(n for (case,status),n in a.items() if case.startswith('core/src/lib.rs') and status=='ok')
            for kind in ['stock','adapter']:
                text=(work/f'{kind}-development.log').read_text()
                drift=text.split('Running unittests src/lib.rs')[-1].split('Doc-tests')[0]
                result[name][kind+'_drift']=sum(map(int,re.findall(r'test result: ok\. (\d+) passed;',drift)))
                assert result[name][kind+'_drift']>0
        if name=='release':
            assert ('release_tool_contract::development_items_have_no_release_exports','ok') in a
        if name=='lists':
            assert ('measure_lists::save_and_load_of_large_lists','ok') in a
            for kind in ['stock','adapter']:
                runs_found=re.findall(r'^(save|load|decode-bytes|decode-records) (1|16) ((?:\d+ ){8}\d+)$',
                                     (work/f'{kind}-lists.log').read_text(),re.M)
                assert len(runs_found)==8
                result[name][kind]={op+'-'+mb:list(map(int,ns.split())) for op,mb,ns in runs_found}
    return result


def run_all(game,work):
    adapted=stage(game,work)
    for f in (game/'core/tests').rglob('*.rs'):
        assert f.read_bytes()==(adapted/f.relative_to(game)).read_bytes()
    for kind,folder in [('stock',game),('adapter',adapted)]:
        env=os.environ.copy()
        if kind=='adapter':
            env.update(GC_ROOT_ABI=str(work/'abi/integration.rs'),RUSTFLAGS=f'-Lnative={work}')
        for name,args in runs.items():
            log=work/f'{kind}-{name}.log'
            print(log,flush=True)
            execute(folder,env,log,args)
    return compare(work)
