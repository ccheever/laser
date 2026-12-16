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
    """Validate both line conventions before joining any group."""
    with (root/'inventory.csv').open() as f:
        inventory = {r['rust_path']: r for r in csv.DictReader(f)}
    own = {p for p, r in inventory.items() if r['group']=='keys'}
    seen = set()
    changed = []
    total = 0
    for group in sorted({r['group'] for r in inventory.values()}):
        path = (root if group=='schedule' else root/group)/'coverage.csv'
        if not path.exists():
            continue
        with path.open() as f:
            reader = csv.DictReader(f)
            rows = list(reader)
        conversions = 0
        for row in rows:
            name = row['rust_path']
            entry = inventory[name]
            assert entry['group']==group and entry['kind']==row['kind'] and name not in seen, name
            seen.add(name)
            raw = (rust/name).read_bytes()
            count = raw.count(b'\n')
            legacy = int(entry['rust_lines'])
            assert legacy in (count, count + int(raw.endswith(b'\n'))), name
            actual = int(row['rust_lines'])
            assert actual in (count, legacy), (name, actual, count, legacy)
            if group=='keys':
                assert actual==count, name
                total += count
                if name == 'game/render-core/src/baked.rs':
                    assert row['status']=='untouched' and row['rung']=='0' and not row['k_paths']
                else:
                    assert row['status'] in (['replayed'] if row['kind']=='test' else ['complete', 'partial'])
                    assert row['rung']=='3' and row['k_paths']
                assert all((root/p).is_file() for p in row['k_paths'].split())
            if actual != legacy:
                row['rust_lines'] = legacy
                conversions += 1
        if conversions:
            copy = stage.parent/path.relative_to(root)
            with copy.open('w', newline='') as f:
                writer = csv.DictWriter(f, fieldnames=reader.fieldnames)
                writer.writeheader()
                writer.writerows(rows)
            changed.append((path, copy))
            print('Verified terminal row conversions', group, conversions, flush=True)
    assert own <= seen and len(own)==10
    print('Checked', len(own), 'Rust paths,', total, 'lines by wc -l', flush=True)
    return total, changed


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
    for vendor in (root/'vendor/base').glob('*.lsrk'):
        assert (latest/vendor.name).read_bytes()==vendor.read_bytes(), vendor.name
        print('Matched', vendor.name, 'to base snapshot', latest.name, flush=True)
shutil.copytree(root, stage.parent, symlinks=True, ignore=shutil.ignore_patterns(
    '.git', '__pycache__', 'target', work.name))
print('Staged keys in', stage, flush=True)
if mode == 'bench':
    run('bench')
elif mode == 'check':
    run('check_replay')
else:
    run('keys_group', mode)
if mode == 'check':
    run('edges')
    count, converted = ledger()
    try:
        if env.get('RC_JOIN_CHECK') != '1':
            run('integrate')
    finally:
        for original, copy in converted:
            shutil.copyfile(original, copy)
    path = stage/'evidence.json'
    data = json.loads(path.read_text())
    data.update(rust_lines=count, mutations=receipts())
    path.write_text(json.dumps(data, indent=2)+'\n')
    print('Evidence in', path, flush=True)
