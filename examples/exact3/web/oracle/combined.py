"""Run every landed group, including after a sibling fails, and join the K."""
from collections import Counter
import csv
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import traceback

from join import build
from offline import restrict

env = os.environ
if env.get('WEB_NO_NETWORK')=='1':
    restrict()
work = Path(env['TMPDIR'])
with open('GROUPS.tsv') as stream:
    rows = list(csv.DictReader(stream, delimiter='\t'))
landed = [r['group'] for r in rows if Path(r['group']).is_dir()]
# Groups the lead holds out of the joined unit until the change requested
# in LEAD-NOTES.md lands. Each hold still counts as a failure.
with open('oracle/held.tsv') as stream:
    held = {r['group']: r['reason'] for r in csv.DictReader(stream, delimiter='\t')}
report = dict(compiler_pin=env.get('K_PIN') or env['LASER_PIN'], rust_pin=env['EXACT3_PIN'],
              landed=landed, held=held, checks={}, joined={}, failures=[])


def inventory():
    root = Path(env['RUST_TREE'])
    owned = {}
    best = {}
    for row in rows:
        group = row['group']
        assert row['needs'] == '-' or set(row['needs'].split(',')) <= owned.keys()
        paths = row['paths'].split(',')
        assert group not in owned and len(set(paths)) == len(paths)
        assert not set(paths).intersection(best)
        owned[group] = set(paths)
        for path in paths:
            best[path] = (0, 'untouched', (root/path).read_bytes().count(b'\n'))
    assert len(best) == 342 and sum(v[2] for v in best.values()) == 151241
    for group in landed:
        ledger = Path('coverage.csv') if group == 'embed' else Path(group)/'coverage.csv'
        if not ledger.is_file():
            report['failures'].append(f'missing {ledger}')
            continue
        seen = set()
        with ledger.open() as stream:
            for row in csv.DictReader(stream):
                path = row['rust_path']
                if path in seen or path not in owned[group]:
                    raise ValueError(f'{ledger}: check assignment of {path}')
                seen.add(path)
                rung, status = int(row['rung']), row['status']
                assert rung in range(5) and status in {'untouched', 'partial', 'complete', 'adapter', 'replayed'}, row
                assert int(row['rust_lines']) == best[path][2], row
                best[path] = (rung, status, best[path][2])
        if seen != owned[group]:
            report['failures'].append(f'{ledger}: missing {sorted(owned[group]-seen)}')
    counts = Counter((rung, status) for rung, status, _ in best.values())
    report['coverage'] = [dict(rung=r, status=s, files=n,
                           lines=sum(lines for a, b, lines in best.values() if (a, b) == (r, s)))
                          for (r, s), n in sorted(counts.items())]
    print('coverage', report['coverage'], flush=True)


def check_group(group):
    if group == 'embed':
        return subprocess.call([sys.executable, '-B', 'oracle/check.py', 'check'])
    script = Path(group)/'check.sh'
    if not script.is_file():
        raise FileNotFoundError(script)
    # A group's standalone check can regenerate evidence. Run in a mirror
    # to respect ownership even if that check exits halfway through.
    if group == 'facts':
        cwd = Path(group)
    else:
        mirror = work/'groups'/group/'examples/exact3'
        if mirror.exists():
            shutil.rmtree(mirror)
        mirror.mkdir(parents=True)
        for path in Path('..').resolve().iterdir():
            if path.name != 'web':
                (mirror/path.name).symlink_to(path, target_is_directory=path.is_dir())
        shutil.copytree(Path.cwd(), mirror/'web', symlinks=True)
        cwd = mirror/'web'/group
    command = 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; source ./check.sh'
    return subprocess.call(['bash', '-c', command, './check.sh'], cwd=cwd)


def attempt(name, action):
    print(f'== {name} ==', flush=True)
    try:
        code = action() or 0
    except Exception as error:
        traceback.print_exc()
        code = 1
        message = str(error).replace(str(Path.cwd()), '$WEB')
        for key in ('TMPDIR','LASER','RUST_TREE','CARGO_TARGET_DIR','HOME'):
            if key in env:
                message = message.replace(env[key], '$'+key)
        report['failures'].append(f'{name}: {message}')
    report['checks'][name] = code
    if code:
        report['failures'].append(f'{name}: exit {code}')


def main():
    task, *chosen = sys.argv[1:]
    if task == 'groups' and (not chosen or set(chosen)-set(landed)):
        raise SystemExit(f'Choose one or more landed groups from {landed}')
    attempt('inventory', inventory)
    if task != 'groups':
        attempt('interfaces', lambda: subprocess.call([sys.executable, '-B', 'oracle/interfaces.py']))
    if task in ('check','groups'):
        for name in landed:
            if task == 'check' or name in chosen:
                attempt(name, lambda: check_group(name))
    if task != 'groups':
        joined = [g for g in landed if g not in held]
        report['joined']['groups'] = joined
        attempt('joined', lambda: build(joined, work, report['joined']))
        for group in held:
            if group in landed:
                report['failures'].append(f'held out of the joined build: {group}: {held[group]}')
    print('failures', report['failures'], flush=True)
    if task == 'groups':
        out = work/('checks-'+'-'.join(chosen)+'.json')
    else:
        out = Path('combined.json') if task == 'check' else work/'joined.json'
    out.write_text(json.dumps(report, indent=2)+'\n')
    sys.exit(bool(report['failures']))


if __name__ == '__main__':
    main()
