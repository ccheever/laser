"""Stage even the shared oracle's writes outside the checkout."""
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

keys = Path.cwd()
root = keys.parent
mode = sys.argv[1] if len(sys.argv) > 1 else 'check'
if mode not in ('build', 'smoke', 'check', 'generated', 'bench', 'record'):
    raise SystemExit('expected build, smoke, check, generated, bench or record')
env = os.environ
env['LASER'] = str(Path(shutil.which(env.get('LASER', 'laser')) or 'laser').resolve(strict=True))
target = Path(env.get('CARGO_TARGET_DIR', tempfile.gettempdir())).resolve()
target.mkdir(exist_ok=True, parents=True)
env['CARGO_TARGET_DIR'] = str(target)
work = Path(tempfile.mkdtemp(prefix='audit.', dir=target))
env['TMPDIR'] = str(work)
stage = work/'render-core'/'keys'
print('Work directory', work, flush=True)


def build():
    from keys_group import source
    unit = work/'unit.lsrk'
    unit.write_text(source(keys))
    for arch, output in [('native64', ['--static-lib', 'libunit.a']), ('wasm32', ['-o', 'unit.wasm'])]:
        args = ['unit.lsrk', '--lean', '--target='+arch]
        report = json.loads(subprocess.check_output([env['LASER'], 'verify', *args, '--json'], cwd=work))
        assert report['ok'] and report['lean_certify_ok']
        subprocess.run([env['LASER'], 'build', *args, '--release', *output], cwd=work, check=True)
        assert (work/output[-1]).stat().st_size
        print(arch, report['verified_fns'], 'functions, Lean',
              report['lean_approved_sites'], '/', report['lean_total_sites'], flush=True)


def ledger():
    with (root/'inventory.csv').open() as f:
        inventory = {r['rust_path']: r for r in csv.DictReader(f) if r['group'] == 'keys'}
    with (keys/'coverage.csv').open() as f:
        rows = list(csv.DictReader(f))
    assert len(rows) == len(inventory) == 10
    assert set(inventory) == {r['rust_path'] for r in rows}
    total = 0
    for row in rows:
        path = row['rust_path']
        raw = (rust/path).read_bytes()
        count = raw.count(b'\n')
        total += count
        assert count == int(row['rust_lines']), path
        assert row['kind'] == inventory[path]['kind']
        if path == 'game/render-core/src/baked.rs':
            assert row['status']=='untouched' and row['rung']=='0' and not row['k_paths']
        else:
            assert row['status'] in (['replayed'] if row['kind']=='test' else ['complete', 'partial'])
            assert row['rung']=='3' and row['k_paths']
        assert all((root/p).is_file() for p in row['k_paths'].split())
        # The shared manifest counts the final empty line. Translate units
        # only in its input copy, after validating both counts against Rust.
        legacy = int(inventory[path]['rust_lines'])
        assert legacy in (count, count + int(raw.endswith(b'\n'))), path
        row['rust_lines'] = legacy
    with (stage/'coverage.csv').open('w') as f:
        out = csv.DictWriter(f, fieldnames=list(rows[0]))
        out.writeheader()
        out.writerows(rows)
    print('Checked', len(rows), 'Rust paths,', total, 'lines by wc -l', flush=True)
    return total


def receipts():
    def digest(path):
        return hashlib.sha256(path.read_bytes()).hexdigest()
    stamp = json.loads((keys/'oracle/mutation-inputs.json').read_text())
    for name, expected in stamp['inputs'].items():
        assert digest(keys/name) == expected, 'review mutation receipts for '+name
    with (keys/'oracle/kmutate.tsv').open() as f:
        runs = list(csv.DictReader(f, delimiter='\t'))
    with (keys/'mutation-survivors.tsv').open() as f:
        assert list(csv.DictReader(f, delimiter='\t')) == [r for r in runs if r['result']=='SURVIVED']
    assert all(r['result'] in ('refused','SURVIVED') for r in runs)
    assert {r['file'] for r in runs} | {'keys/'+p for p in stamp['no_sites']} == {'keys/'+p for p in (keys/'sources.order').read_text().split()}
    return dict(faults=len(runs), refused=sum(r['result']=='refused' for r in runs),
                receipt_sha256=digest(keys/'oracle/mutation-inputs.json'), pins=stamp['pins'])


def run(script, *args):
    subprocess.run([sys.executable, '-B', 'oracle/'+script+'.py', *args], cwd=stage, check=True)


if mode == 'build':
    build()
    sys.exit()
rust = Path(env.get('RUST_TREE') or env['EXACT3_BASE']).resolve(strict=True)
env['RUST_TREE'] = str(rust)
if 'EXACT3_PIN' not in env:
    env['EXACT3_PIN'] = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=rust, text=True).strip()
if mode == 'check' and env.get('RC_JOIN_CHECK') != '1':
    latest = max(p for p in (root.parents[1]/'base/snapshot').iterdir() if p.is_dir())
    assert (latest/'text.lsrk').read_bytes() == (root/'vendor/base/text.lsrk').read_bytes()
shutil.copytree(root, stage.parent, symlinks=True, ignore=shutil.ignore_patterns(
    '.git', '__pycache__', 'target', work.name))
print('Staged keys in', stage, flush=True)
if mode == 'bench':
    run('bench')
else:
    run('keys_group', mode)
if mode == 'check':
    run('edges')
    count = ledger()
    if env.get('RC_JOIN_CHECK') != '1':
        run('integrate')
    shutil.copyfile(keys/'coverage.csv', stage/'coverage.csv')
    path = stage/'evidence.json'
    data = json.loads(path.read_text())
    data.update(rust_lines=count, mutations=receipts())
    path.write_text(json.dumps(data, indent=2)+'\n')
    print('Evidence in', path, flush=True)
