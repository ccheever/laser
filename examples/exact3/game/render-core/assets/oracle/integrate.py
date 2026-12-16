"""Run the lead's production join and real tests in a disposable target."""
import csv
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

assets = Path(__file__).resolve().parents[1]
rust = Path(os.environ['RUST_TREE']).resolve()
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
laser = os.environ['LASER']
work = Path(tempfile.mkdtemp(prefix='asset-join.', dir=target))
print('Integration logs in', work, flush=True)
os.environ['TMPDIR'] = str(work)
root = work/'render-core'
shutil.copytree(assets.parent, root, symlinks=True)

# Some ledgers count newlines while the shared manifest includes a terminal
# empty line. Check both against the pin before translating the scratch CSV.
with (root/'inventory.csv').open() as f:
    inventory = {r['rust_path']:r for r in csv.DictReader(f)}
for ledger in root.glob('*/coverage.csv'):
    with ledger.open() as f:
        rows = list(csv.DictReader(f))
    for r in rows:
        path = r['rust_path']
        raw = (rust/path).read_bytes()
        valid = {raw.count(b'\n'), len(raw.split(b'\n'))}
        assert {int(r['rust_lines']),int(inventory[path]['rust_lines'])} <= valid, path
        r['rust_lines'] = inventory[path]['rust_lines']
    with ledger.open('w', newline='') as f:
        writer = csv.DictWriter(f,rows[0].keys())
        writer.writeheader()
        writer.writerows(rows)

sys.path[:0] = [str(root/'oracle'), str(root/'oracle/adapter')]
import join
import overlay
import pool
import observe
import adopt
adopt.stage(root)
entries = observe.install(root)

commands = []
def run(*args, cwd=work, label=None, env=None):
    p = subprocess.run(args,cwd=cwd,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (work/(label or f'cmd{len(commands)}')).write_text(p.stdout)
    short = ' '.join(map(str,args))
    for path,key in [(work,'work'),(target,'CARGO_TARGET_DIR'),(rust,'RUST_TREE'),(laser,'LASER')]:
        short = short.replace(str(path),'$'+key)
    commands.append(dict(command=short,exit=p.returncode))
    if p.returncode:
        raise SystemExit(short+'\n'+p.stdout[-3500:])
    return p.stdout

join.work = work
graph = join.join(join.manifest()[0])
timing = sys.argv[1:]==['bench']
stock = pool.compile_pool(run,work,rust,os.environ.copy(),'stock')
if not timing: stock_tests=observe.stock_tests(run,rust)
tree, digest = overlay.prepare(run,work,rust,target,laser,trace=not timing)
os.environ['CARGO_TARGET_DIR'] = str(target/'assets-integration')
joined = pool.compile_pool(run,work,tree,os.environ.copy(),'joined')
if timing:
    pool.bench(work,stock,joined)
    sys.exit()
pool_routes = pool.check(work,stock,joined)
game = tree/'game'
base = ['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-game-render-core']
print('Running both suites',flush=True)
log = run(*base,'-p','exact-game-2d','--','--test-threads=2',cwd=game,label='adapter.log')
packages = {k: dict(passed=0,ignored=0) for k in ('exact_game_render_core','exact_game_2d')}
for line in log.splitlines():
    if 'Running unittests' in line or 'Doc-tests ' in line:
        current = next(key for key in packages if key in line)
    result = re.match(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',line)
    if result:
        packages[current]['passed'] += int(result[1])
        packages[current]['ignored'] += int(result[2])
assert all(p['passed'] for p in packages.values()) and 'Doc-tests' in log
print(packages,flush=True)
cases = {}
for module in ('asset_geometry','mesh_transfers','mips'):
    names = re.findall(r'^test '+module+r'::([\w:]+)(?: - should panic)? \.\.\. ok$',log,re.M)
    assert len(names)==(rust/f'game/render-core/tests/{module}.rs').read_text().count('#[test]')>0
    cases[module] = names
trace = run(*base,'--test','suite','--','--test-threads=1','--show-output',
            cwd=game,label='trace.log',env=dict(os.environ,RC_CHECK_CALL='trace'))
assert 'NOT RUN:' not in trace and 'ADAPTER:' in trace
positive = set(re.findall(r'^test ([\w:]+) \.\.\. ok$',trace,re.M))
routes = {}
for name,body in re.findall(r'^---- ([\w:]+) stdout ----\n(.*?)(?=^---- |^successes:|\Z)',trace,re.M|re.S):
    if name not in positive: continue
    for entry in entries.intersection(re.findall(r'ENTERED (rc_\w+)',body)):
        routes.setdefault(entry,[]).append(('ADAPTER:' in body, name))
exe = Path(re.search(r'Running tests/suite.rs \((.*)\)',trace)[1])
witnesses = pool_routes
unit = Path(re.search(r'Running unittests src/lib.rs \((.*exact_game_render_core-[0-9a-f]+)\)',log)[1])
control = 'seeded_sorted_vector_geometry_reaches_is_refused'
assert 'test result: ok. 1 passed' in run(unit,control,cwd=game/'render-core')
negative = subprocess.run([unit,control],env=dict(os.environ,RC_CHECK_CALL='rc_assets_cache'),
                          cwd=game/'render-core',text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
assert negative.returncode and 'BYPASSED rc_assets_cache' in negative.stdout and 'test result: FAILED' in negative.stdout
witnesses['rc_assets_cache']=control
for entry,choices in sorted(routes.items()):
    for _,name in sorted(choices):
        p = subprocess.run([exe,'--exact',name,'--test-threads=1'],cwd=game/'render-core',
                           env=dict(os.environ,RC_CHECK_CALL=entry),text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        if p.returncode and 'BYPASSED '+entry in p.stdout and 'test result: FAILED' in p.stdout:
            witnesses[entry] = name
            (work/(entry+'.log')).write_text(p.stdout)
            break
print('Entry witnesses', len(witnesses), 'of', len(entries), flush=True)
observed = observe.verify(work,game,exe,unit,routes,witnesses)
substitutions=observe.substitute(work,rust,stock_tests,observed)
report = dict(stock_observations=substitutions,refused_replacements=observed,commands=commands,archive_sha256=digest,source_sha256=graph['sha256'],
              packages=packages,cases=cases,device_opens=trace.count('ADAPTER:'),
              refused_bypasses=witnesses,unwitnessed=sorted(entries-witnesses.keys()),
              lean={arch:{k:v for k,v in graph[arch].items() if k!='residuals_by_function'}
                    for arch in ('native64','wasm32')})
(work/'integration.json').write_text(json.dumps(report,indent=2)+'\n')
assert set(witnesses)==entries,sorted(entries-witnesses.keys())
if len(sys.argv)==2:
    Path(sys.argv[1]).write_text(json.dumps(report,indent=2)+'\n')
    sys.exit()
evidence = assets/'evidence.json'
data = json.loads(evidence.read_text())
data['rungs']['3'] = report
evidence.write_text(json.dumps(data,indent=2)+'\n')
