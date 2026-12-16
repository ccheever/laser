"""Run the assigned tests in two separate trees and compare names and dispositions."""
from pathlib import Path
import os
import subprocess
import re
import json
import csv


def cases(tree):
    names = []
    for row in csv.DictReader(Path('coverage.csv').open()):
        path = Path(row['rust_path'])
        if row['kind']!='test' or path.name=='fixture_gate.rs':
            continue
        prefix = 'tests::' if path.name=='tests.rs' else 'tests::'+path.stem+'::'
        body = (tree/path).read_text()
        for hit in re.finditer(r'^( *)#\[test\]\n(?: *#\[.*\]\n)* *fn (\w+)\(',body,re.M):
            inner = 'hourly::' if hit[1] else ''
            names.append(prefix+inner+hit[2])
    return names


def suite(tree, work, kind, commands):
    target = str(work/('target-'+kind))
    env = dict(os.environ,CARGO_TARGET_DIR=target)
    results = {}
    for part, flags in [('lib',['--lib','--','--test-threads=1','--exact',*cases(tree)]),
                        ('fixture',['--test','fixture_gate','--','--test-threads=1'])]:
        cmd = ['cargo','test','--offline','--locked','-p','exact-loop',*flags]
        commands.append(kind+' '+' '.join(cmd))
        log=work/(kind+'-'+part+'.log')
        with log.open('w') as out:
            proc=subprocess.run(cmd,cwd=tree,env=env,stdout=out,stderr=subprocess.STDOUT)
        text=log.read_text()
        rows=dict(re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)',text,re.M))
        if not rows or 'test result:' not in text or proc.returncode not in (0,101):
            raise RuntimeError(text[-2200:])
        assert bool(proc.returncode)==('FAILED' in rows.values())
        results.update(rows)
        print(kind,part,len(rows),[n for n,r in rows.items() if r=='FAILED'],flush=True)
    (work/(kind+'-results.json')).write_text(json.dumps(results,indent=2))
    return results
