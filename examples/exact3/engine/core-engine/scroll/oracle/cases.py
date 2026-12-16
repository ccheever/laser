"""Enumerate the five assigned integration targets and their cfgs."""
import csv
from pathlib import Path
import re
import harness as h
import subprocess

configs = {'portable': [], 'standard': ['exact_native','exact_typography','exact_canvas_images'], 'native': ['exact_native','exact_typography','exact_canvas_images','exact_host_appkit']}


def roster(config):
    active = {'feature = "development"', *configs[config]}
    result = {}
    with open('coverage.csv') as stream:
        for row in csv.DictReader(stream):
            path = Path(row['rust_path'])
            source = (h.rust/path).read_text()
            guard = re.search(r'(?m)^#!\[cfg\(([^)]+)\)\]', source)
            if guard and guard[1] not in active:
                continue
            names = re.findall(r'(?m)^(?:#\[cfg\(([^)]+)\)\]\n)?#\[test\]\nfn (\w+)\(',source)
            assert len(names)==source.count('#[test]'),path
            for flag,name in names:
                if flag and flag not in active: continue
                assert name not in result, name
                result[name]=path.stem
    return result


def launch(config,label):
    flags = configs[config]
    env = dict(h.env,RUSTFLAGS=' '.join('--cfg '+f for f in flags))
    names=roster(config)
    cmd=['cargo','test','--offline','--locked','-p','exact-core-engine','--features','development','--no-fail-fast']
    for target in sorted(set(names.values())):
        cmd+=['--test',target]
    print(config,label,*cmd,flush=True)
    file=h.work/(config+'-'+label+'.log')
    with file.open('w') as stream:
        run=subprocess.run(cmd,cwd=h.tree,env=env,stdout=stream,stderr=subprocess.STDOUT)
    log=file.read_text()
    assert run.returncode==0,log[-1500:]
    passed=re.findall(r'^test (\S+) \.\.\. ok$',log,re.M)
    assert len(set(passed))==len(passed) and set(passed)==set(names),set(passed)^set(names)
    return dict(command=' '.join(cmd),cfg=flags,passed=len(passed))
