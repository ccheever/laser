"""Run every evidence writer in a temporary checkout of the renderer."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

assets = Path(__file__).resolve().parents[1]
renderer = assets.parent
env = os.environ
mode = sys.argv[1] if len(sys.argv) == 2 else 'check' if len(sys.argv) == 1 else ''
if mode not in ('build', 'check', 'integration', 'bench', 'record', 'generated', 'smoke'):
    raise SystemExit('usage: check.sh [build|check|integration|bench|record|generated|smoke]')
if not __debug__:
    raise SystemExit('The audit requires Python assertions')

for key in ('CARGO_TARGET_DIR', 'LASER_CACHE_DIR'):
    directory = Path(env[key]).resolve()
    directory.mkdir(parents=True, exist_ok=True)
    env[key] = str(directory)
target = Path(env['CARGO_TARGET_DIR'])
if target.is_relative_to(renderer):
    raise SystemExit('Use a build directory outside render-core')
work = Path(tempfile.mkdtemp(prefix='assets-proof.', dir=target))
env['TMPDIR'] = str(work)
print('Asset run in', work, flush=True)
for key in ('LASER', 'LASER_LEAN_CHECK'):
    env[key] = str(Path(shutil.which(env[key]) or env[key]).resolve())
version = subprocess.check_output([env['LASER'], '--version'], text=True).strip()
pin = re.search(r'\bgit=([0-9a-f]{40})\b', version)[1]
for key in ('LASER_PIN', 'K_PIN'):
    if env.get(key) and env[key] != pin:
        raise SystemExit(f'{key} does not match {version}')
    env[key] = pin
print(version, flush=True)

def build():
    # Neither variant reads a Rust tree, including for provider discovery.
    sys.path.insert(0, str(renderer/'oracle'))
    import adopt
    from group import source
    env.pop('RUST_TREE', None)
    for unit, code in [('standalone', source(assets)), ('published', adopt.source())]:
        path = unit+'.lsrk'
        (work/path).write_text(code)
        for arch in ('native64', 'wasm32'):
            args = [env['LASER'], 'verify', path, '--lean', '--target='+arch, '--json']
            result = json.loads(subprocess.check_output(args, cwd=work))
            assert result['ok'] and result['lean_certify_ok']
            print(unit, arch, 'Lean', result['lean_approved_sites'], 'of', result['lean_total_sites'], flush=True)
            output = ['--static-lib', 'lib'+unit+'.a', '--emit-abi', unit+'-abi'] if arch=='native64' else ['-o', unit+'.wasm']
            with (work/(unit+'-'+arch+'.log')).open('w') as log:
                subprocess.run([env['LASER'], 'build', path, '--release', '--lean', '--target='+arch, *output],
                               cwd=work, stdout=log, check=True)

if mode == 'build':
    build()
    sys.exit()

tree = env.get('RUST_TREE') or env.get('EXACT3_BASE')
if not tree:
    raise SystemExit('Set RUST_TREE to the pinned Exact3 checkout')
rust = Path(tree).resolve()
env['RUST_TREE'] = str(rust)
if env.get('BUN'):
    bun = Path(shutil.which(env['BUN']) or env['BUN']).resolve()
    env['PATH'] = str(bun.parent)+os.pathsep+env['PATH']
rustc = subprocess.check_output(['rustc', '--version'], cwd=rust/'game', text=True).strip()
print(rustc, flush=True)
if not env.get('EXACT3_PIN'):
    env['EXACT3_PIN'] = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=rust, text=True).strip()

# The lead may run just the isolated group from an already staged tree.
standalone = mode=='check' and env.get('RC_JOIN_CHECK')=='1'
def check_base():
    snapshots = renderer.parents[1]/'base/snapshot'
    latest = max((p for p in snapshots.iterdir() if p.name.isdigit()), key=lambda p:int(p.name))
    matches = {}
    for provider in [renderer/'vendor/base', renderer/'values/vendor/base']:
        for path in sorted(provider.rglob('*.lsrk')):
            expected = latest/path.relative_to(provider)
            assert path.read_bytes()==expected.read_bytes(), (path, expected)
            name = str(path.relative_to(renderer))
            matches[name] = hashlib.sha256(path.read_bytes()).hexdigest()
            print(name, 'matches base snapshot', latest.name, flush=True)
    assert matches
    return dict(snapshot=latest.name, sha256=matches)

def ledger():
    with (assets/'coverage.csv').open() as table:
        rows = list(csv.DictReader(table))
    paths = {r['rust_path'] for r in rows}
    assert len(rows)==len(paths)
    with (renderer/'inventory.csv').open() as table:
        assert paths=={r['rust_path'] for r in csv.DictReader(table) if r['group']=='assets'}
    for row in rows:
        path = row['rust_path']
        assert int(row['rust_lines'])==(rust/path).read_bytes().count(b'\n'), path
        if row['kind']=='test':
            assert row['status']=='replayed', row
        for name in row['k_paths'].split():
            assert (renderer/name).is_file(), name
    for other in renderer.parents[1].rglob('coverage.csv'):
        if other==assets/'coverage.csv':
            continue
        with other.open() as table:
            assert paths.isdisjoint(r.get('rust_path') for r in csv.DictReader(table)), other
    return dict(files=len(paths), lines=sum(int(r['rust_lines']) for r in rows))

coverage = ledger()
base = None if standalone or mode in ('smoke','record','generated') else check_base()
stage = work/'render-core'
shutil.copytree(renderer, stage, symlinks=True)
group = stage/'assets'
evidence = group/'evidence.json'
evidence.unlink(missing_ok=True)
def run(script, *args):
    subprocess.run([sys.executable, script, *args], cwd=group, check=True)

if mode in ('record','generated','smoke','bench'):
    run('../oracle/group.py', mode)
    if mode=='bench':
        run('oracle/debug.py','bench')
        run('oracle/integrate.py','bench')
    if mode=='record':
        print('Generated vectors', group/'oracle/vectors.txt')
    sys.exit()

proof = work/'integration.json'
if mode=='integration':
    run('oracle/integrate.py', proof)
    print('Integration evidence', proof)
    sys.exit()

integration = None
if not standalone:
    integration = subprocess.Popen([sys.executable, 'oracle/integrate.py', proof], cwd=group)
try:
    run('../oracle/group.py', 'check')
    run('oracle/debug.py')
    run('oracle/contracts.py')
    run('oracle/receipts.py')
finally:
    if integration is not None:
        status = integration.wait()
        if status:
            raise SystemExit(f'Integration failed with status {status}')
data = json.loads(evidence.read_text())
assert data['compiler']==pin and data['rustc']==rustc
data.update(laser_version=version, coverage=coverage)
if integration is not None:
    data['base'] = base
    data['rungs']['3'] = json.loads(proof.read_text())
    entries = set(data['return_substitutions']['refused'])
    for key in ('refused_bypasses', 'refused_replacements', 'stock_observations'):
        assert entries==set(data['rungs']['3'][key]), key
    assert not data['rungs']['3']['unwitnessed']
output = work/'evidence.json'
output.write_text(json.dumps(data, indent=2)+'\n')
print('Asset evidence', output, flush=True)
