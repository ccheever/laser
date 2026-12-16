"""Print the aggregate ledger after checking the group's evidence and path ownership."""
import argparse
import collections
import csv
import hashlib
import json
import os
from pathlib import Path
import sys

g = Path(__file__).resolve().parents[1]


def read(path, separator=','):
    with path.open(newline='') as stream:
        return list(csv.DictReader(stream, delimiter=separator))


def claim_source(group, name):
    # Some first manifests are crate-relative. Others are group-relative.
    for path in (g / group / name, g / name):
        if path.is_file() and path.resolve().is_relative_to(g):
            return str(path.resolve().relative_to(g))
    raise ValueError(f'{group} has no file {name}')


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--groups', action='store_true',
                    help='report individual group receipts while a new combined run is pending')
parser.add_argument('--pending', action='store_true',
                    help='print just the untouched rows still awaiting a group ledger')
parser.add_argument('--newlines', action='store_true',
                    help='use wc -l counts from the pinned Rust tree for the audit')
parser.add_argument('--receipts', type=Path, help='group evidence captured by one combined check')
args = parser.parse_args()
evidence_root = args.receipts or g
if args.newlines and not os.environ.get('RUST_TREE'):
    parser.error('--newlines needs RUST_TREE')
pending = set()
sys.dont_write_bytecode = True
from paths import inventory

rows = inventory()
assignments = {r['rust_path']: r['notes'] for r in rows}
index = {r['rust_path']: r for r in rows}
assert len(rows) == len(index) == 166 and sum(int(r['rust_lines']) for r in rows) == 55081
checks = json.loads((g / 'evidence.json').read_text())
base = set(checks['rungs']['3']['files'])
allowed = {checks['compiler_pin']}
if args.groups and args.receipts:
    # While the new receipt is being assembled, the checkout still
    # contains its predecessor. Use only this invocation's build pin.
    run_pin = (args.receipts.parent / 'compiler-pin').read_text().strip()
    if not run_pin:
        raise ValueError('missing build compiler revision')
    allowed = {run_pin}
elif args.groups:
    # Earlier receipts remain visible only in the individual summary.
    # A combined receipt must still match the exact build pin.
    allowed.add('335a4d4504eec71fe52b2eec6c4cfcbad0c7b039')
    allowed.add('91ed8193ec878057442a32463ff2c33e4a7b57be')
    allowed.add('9d7587d8ff26367b49c573e7b913cfbdd79e2d64')
    allowed.add('2f0700f0c59dbe568fb89bcc0548a577065dcede')
    allowed.add('378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe')
    if 'KPORT' in os.environ and (Path(os.environ['KPORT']) / 'compiler-pin').is_file():
        allowed.add((Path(os.environ['KPORT']) / 'compiler-pin').read_text().strip())
    else:
        for key in ('K_PIN', 'LASER_PIN', 'COMPILER_PIN'):
            if os.environ.get(key):
                allowed.add(os.environ[key])
                break
receipts = checks['joined'].get('group_receipts', {})
for plan in read(g / 'GROUPS.tsv', '\t'):
    group = plan['group']
    owned = set(plan['paths'].split(','))
    assert owned == {path for path, owner in assignments.items() if owner == group}, group
    ledger = g / group / 'coverage.csv'
    if not ledger.is_file():
        assert not (g / group / 'check.sh').exists(), group
        pending.update(owned)
        continue
    claims = read(ledger)
    assert len(claims) == len(owned) and {r['rust_path'] for r in claims} == owned, group
    # Every file at this pin ends with a newline. The assignment counts
    # the terminal empty string, wc -l does not. Reject mixed conventions.
    delta = {int(index[c['rust_path']]['rust_lines']) - int(c['rust_lines']) for c in claims}
    assert delta in ({0}, {1}), (group, delta)
    if delta == {1}:
        print(group, 'uses newline counts.', file=sys.stderr)
    for c in claims:
        row = index[c['rust_path']]
        assert row['kind'] == c['kind'], c['rust_path']
        if os.environ.get('RUST_TREE'):
            source = (Path(os.environ['RUST_TREE']) / c['rust_path']).read_bytes()
            assert source.endswith(b'\n') and source.count(b'\n')+1 == int(row['rust_lines']), c['rust_path']
    receipt = evidence_root / group / 'evidence.json'
    if args.receipts and (g / group / 'check.sh').is_file() and not receipt.exists():
        raise ValueError(f'{group} has no receipt from this run')
    if not receipt.exists():
        # Planning-only groups have no executable claims yet.
        assert not (g / group / 'check.sh').exists(), group
        assert all(c['status'] == 'untouched' and c['rung'] == '0' and not c['k_paths']
                   and index[c['rust_path']]['status'] == 'untouched' for c in claims), group
        continue
    raw = receipt.read_bytes()
    recorded = receipts.get(group, {})
    matched = hashlib.sha256(raw).hexdigest() == recorded.get('sha256')
    if not matched and not args.groups:
        raise ValueError(f'{group} has no matching combined receipt')
    proof = json.loads(raw)
    if group == 'world':
        for level in (2, 3):
            claimed = {r['rust_path'] for r in claims if int(r['rung']) >= level}
            covered = proof['rungs'].get(str(level), {}).get('files', [])
            supported = set(covered)
            # The lead already proved the four roll methods at rung 3.
            # World owns that one CSV row, even on a narrower group run.
            if level == 3:
                supported.update(owned & base)
            assert claimed == supported, (group, level, claimed ^ supported)
    compiler = proof.get('compiler_pin', proof.get('compiler'))
    assert compiler in allowed, (group, compiler)
    assert proof.get('exact3_pin', proof.get('exact3', proof.get('rust'))) == checks['exact3_pin'], group
    if not matched:
        print(group, 'individual receipt only at', compiler, file=sys.stderr)
    for claim in claims:
        path = claim['rust_path']
        row = index[path]
        level = claim['rung']
        assert level in ('0', '1', '2', '3', '4'), path
        assert claim['status'] in ('untouched', 'partial', 'complete', 'adapter', 'replayed')
        assert (level == '0') == (claim['status'] == 'untouched'), path
        if group == 'archives' and level == '2' and 'differential' in proof:
            diff = proof['differential']
            assert 'rung1' in proof and 'laser test' in diff['command']
            assert min(diff[k] for k in ('passed', 'recorded', 'mutations', 'prefixes')) > 0
            assert diff['wasm'] >= diff['prefixes']
        elif level != '0':
            assert level in proof.get('rungs', {}) or 'rung' + level in proof, (group, path, level)
        if path in base and group == 'delivery':
            assert claim['status'] == 'complete' and level == '3'
            assert path.removeprefix('game/core/') in proof['base']['rows']
            for name in claim['k_paths'].split():
                assert (g / name).is_file()
            row.update(status='complete', rung='3', k_paths=claim['k_paths'], notes=claim['notes'])
            continue
        if path in base:
            assert path == 'game/core/src/world.rs' and group == 'world'
            assert claim['status'] == 'partial'
            sources = [claim_source(group, name) for name in claim['k_paths'].split()]
            assert level == '3'
            row.update(status='partial', rung=level, k_paths=' '.join(dict.fromkeys(['base/world_chance.lsrk', *sources])),
                       notes=claim['notes'])
            continue
        paths = [claim_source(group, name) for name in claim['k_paths'].split()]
        assert bool(paths) == (level != '0'), path
        row.update(status=claim['status'], rung=level, k_paths=' '.join(paths),
                   notes=f"{group}. {claim['notes']}" if paths else group)

counts = collections.Counter()
lines = collections.Counter()
for row in rows:
    if args.newlines:
        data = (Path(os.environ['RUST_TREE']) / row['rust_path']).read_bytes()
        count = data.count(b'\n')
        assert data.endswith(b'\n') and count+1 == int(row['rust_lines']), row['rust_path']
        row['rust_lines'] = str(count)
    counts[row['status']] += 1
    lines[row['status']] += int(row['rust_lines'])
for status in sorted(counts):
    print(status, counts[status], 'files', lines[status], 'lines', file=sys.stderr)
print('Highest rung', dict(sorted(collections.Counter(r['rung'] for r in rows).items())), file=sys.stderr)
out = csv.DictWriter(sys.stdout, fieldnames=rows[0].keys(), lineterminator='\n')
out.writeheader()
out.writerows(r for r in rows if not args.pending or r['rust_path'] in pending)
