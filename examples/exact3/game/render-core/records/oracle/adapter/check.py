"""Build the lead's unchanged join. Keep all non-records evidence in scratch."""
import csv
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

group = Path.cwd()
root = group.parent
sys.path[:0] = [str(root/'oracle'), str(root/'oracle/adapter')]
import join
import overlay

rust = Path(os.environ['RUST_TREE']).resolve()
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
laser = os.environ['LASER']
work = Path(tempfile.mkdtemp(prefix='records-join.', dir=target))
os.environ['TMPDIR'] = str(work)
print('Combined build in', work, flush=True)
commands = []

def run(*args, cwd=work, label=None, compare=False):
    cmd = list(map(str,args))
    p = subprocess.run(cmd, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    log = label or f'log{len(commands)}'
    (work/log).write_text(p.stdout)
    short = ' '.join(cmd).replace(str(work),'$work').replace(str(target),'$CARGO_TARGET_DIR')
    short = short.replace(str(root),'$crate').replace(str(rust),'$RUST_TREE').replace(laser,'$LASER')
    commands.append(dict(command=short,exit=p.returncode,log=log))
    if p.returncode and not compare:
        sys.exit(short+'\n'+p.stdout[-3000:])
    return p.stdout

def layout(tree, name):
    text = run('cargo','test','--offline','--locked','--release','--lib','-p','exact-game-render-core',
               'records::tests::',cwd=tree/'game',label=name+'.log',compare=True)
    tests = dict(re.findall(r'^test records::tests::(\w+) \.\.\. (ok|FAILED)$', text, re.M))
    assert tests and 'test result:' in text, text[-2000:]
    failures = sorted(k for k,v in tests.items() if v=='FAILED')
    print(name,tests,flush=True)
    return dict(tests=tests, failures=failures, sizes=re.findall(r'left: (\d+)\s+right: (\d+)',text))

join.work = work
with (root/'GROUPS.tsv').open() as f:
    groups = {row['group']:row for row in csv.DictReader(f,delimiter='\t')}
with (group/'coverage.csv').open() as f:
    rows = list(csv.DictReader(f))
assert sorted(r['rust_path'] for r in rows)==sorted(groups['records']['paths'].split(','))
for row in rows:
    assert int(row['rust_lines']) == len((rust/row['rust_path']).read_bytes().splitlines()),row
joined = join.join(list(groups))
stock = layout(rust,'stock')
result = overlay.integrate(run,work,rust,target,laser)
adapted = layout(work/'overlay','adapter-release')
assert stock['tests']==adapted['tests'], (stock,adapted)
report = json.loads((group/'evidence.json').read_text())
entries = set()
for path in join.sources(group):
    entries.update(re.findall(r'@export_abi\npub fn (rc_\w+)',path.read_text()))
proof = {k:result[k] for k in ('archive_sha256','programs','packages','exact_game_post_selected')}
proof['cases'] = result['group_cases']['records']
proof['refused_bypasses'] = {k:v for k,v in result['refused_bypasses'].items()
                              if k in entries or k.startswith('rc_payload_')}
assert entries <= proof['refused_bypasses'].keys(), entries-proof['refused_bypasses'].keys()
proof['release_layout'] = dict(stock=stock,adapter=adapted)
proof['commands'] = commands
proof['join'] = dict(command='python3 oracle/adapter/check.py',sha256=joined['sha256'])
for name in ('native64','wasm32'):
    proof['join'][name]={k:v for k,v in joined[name].items() if isinstance(v,int)}
report['rungs']['3'] = proof
(group/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
print(proof['packages'],len(proof['refused_bypasses']),'records bypasses refused')
