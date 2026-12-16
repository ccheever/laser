"""Skip K one binding and one facade entry at a time; the check must notice (R9; audit round 3, R5).

A facade that answers a public function in Rust never calls, or ignores,
the binding behind it, so skipping that binding changes nothing. An entry
that calls K and then returns the Rust answer is not found that way when
its bindings serve other entries too, so each facade entry is also run
with every K call it makes skipped (CE_SKIP=entry:ID; skip.py). For each
binding and each entry:

1. the observed workload (the release `observe` binary behind the
   adapter comparison) must exit nonzero or write a different vector, or
2. failing that, one of the facade's test executables must fail a test
   that passes unskipped (the failures of an unskipped run are the
   baseline, WORKAROUNDS lesson 7).

Anything that passes both is reported as SURVIVED and the check fails.
Bindings the facade does not use are listed with their reason in
oracle/adapter/unbound.tsv, entries whose skip gives the unskipped answer on their whole input
domain in oracle/adapter/entries.tsv, each with the argument. Neither may be skipped silently: an unbound
binding must not occur in the facade, and a listed entry must survive.

    python3 oracle/adapter/each.py [--only NAME ...]
"""
from concurrent.futures import ThreadPoolExecutor
import json
import math
import os
from pathlib import Path
import re
import struct
import subprocess
import sys
import tempfile

S = Path(os.environ['S'])
adapter = S / 'adapter'
names = (S / 'bindings.txt').read_text().split()
entries = (S / 'entries.txt').read_text().split()
unbound = {}
for line in Path('oracle/adapter/unbound.tsv').read_text().splitlines()[1:]:
    pattern, reason = line.split('\t')
    unbound[pattern] = reason
plain = {}
for line in Path('oracle/adapter/entries.tsv').read_text().splitlines()[1:]:
    entry, reason = line.split('\t')
    assert entry in entries, f'{entry} is listed in entries.tsv but is not a facade entry'
    plain[entry] = reason
facade = '\n'.join((Path('oracle/adapter') / f).read_text() for f in
                   ('bridge.rs', 'handles.rs', 'redirect.rs', 'strings.rs', 'lists.rs', 'expressions.rs'))
used = set(re.findall(r'\bk::(\w+)', facade)) | set(re.findall(r'\bredirect::(\w+)', facade))


def excluded(name):
    return next((p for p in unbound if re.fullmatch(p, name)), None)


for name in names:
    if excluded(name):
        assert name not in used, f'{name} is listed as unbound but the facade calls it'
targets = [n for n in names if not excluded(n)] + [f'entry:{e}' for e in entries]
only = sys.argv[sys.argv.index('--only') + 1:] if '--only' in sys.argv else None
if only:
    targets = only
assert targets

env = dict(os.environ)
build = subprocess.run(['cargo', 'build', '--release', '--offline', '--locked', '--bin', 'observe'],
                       cwd=adapter, env=env, capture_output=True, text=True)
assert build.returncode == 0, build.stderr[-2000:]
meta = json.loads(subprocess.run(['cargo', 'metadata', '--format-version=1', '--no-deps', '--offline'],
                                 cwd=adapter, env=env, capture_output=True, text=True, check=True).stdout)
observe = Path(meta['target_directory']) / 'release' / 'observe'
assert observe.is_file(), observe
tests = []
listing = subprocess.run(['cargo', 'test', '--workspace', '--offline', '--locked', '--no-run',
                          '--message-format=json'], cwd=adapter, env=env, capture_output=True, text=True)
assert listing.returncode == 0, listing.stderr[-2000:]
for line in listing.stdout.splitlines():
    if line.startswith('{'):
        m = json.loads(line)
        if m.get('reason') == 'compiler-artifact' and m.get('executable') and m['profile'].get('test'):
            tests.append((m['executable'], Path(m['manifest_path']).parent))
assert tests


def failures(r):
    return frozenset(re.findall(r'^test (\S+) \.\.\. FAILED', r.stdout, re.M))


def suite(exe, home, run_env):
    r = subprocess.run([exe, '--test-threads=1'], cwd=home, env=run_env,
                       capture_output=True, text=True, timeout=600)
    if r.returncode != 0 and not failures(r):
        return frozenset(['<exit %d>' % r.returncode])
    return failures(r)


baseline = {exe: suite(exe, home, env) for exe, home in tests}


def rows(data):
    while data:
        n = 44 + sum(struct.unpack_from('<IIII', data, 28))
        yield data[:n]
        data = data[n:]


def same_row(name, a, b):
    if a == b:
        return True
    if name == 'rem.bin' and a[:-8] == b[:-8]:
        return all(math.isnan(struct.unpack_from('<d', v, len(v) - 8)[0]) for v in (a, b))
    return False


reference = {p.name: p.read_bytes() for p in (S / 'ref/vectors').iterdir() if p.is_file()}


def changed(folder):
    actual = {p.name: p.read_bytes() for p in folder.iterdir() if p.is_file()}
    if actual.keys() != reference.keys():
        return 'files ' + ' '.join(sorted(actual.keys() ^ reference.keys()))
    for name in sorted(reference):
        want, got = reference[name], actual[name]
        if name.endswith('.data'):
            if want != got:
                return name
            continue
        w, g = list(rows(want)), list(rows(got))
        if len(w) != len(g):
            return f'{name} rows {len(g)}/{len(w)}'
        for i, (a, b) in enumerate(zip(w, g)):
            if not same_row(name, a, b):
                return f'{name} row {i}'
    return None


def probe(name):
    run_env = dict(env, CE_SKIP=name)
    with tempfile.TemporaryDirectory(dir=S) as tmp:
        (Path(tmp) / 'vectors').mkdir()
        try:
            r = subprocess.run([observe], cwd=tmp, env=run_env, capture_output=True, timeout=300)
        except subprocess.TimeoutExpired:
            return f'refused {name} observe timeout'
        if r.returncode != 0:
            return f'refused {name} observe exit {r.returncode}'
        why = changed(Path(tmp) / 'vectors')
        if why:
            return f'refused {name} vectors {why}'
    for exe, home in tests:
        try:
            r = subprocess.run([exe, '--test-threads=1'], cwd=home, env=run_env,
                               capture_output=True, text=True, timeout=600)
        except subprocess.TimeoutExpired:
            return f'refused {name} test timeout {Path(exe).name}'
        failed = failures(r) if r.returncode == 0 or failures(r) else frozenset(['<exit %d>' % r.returncode])
        if failed != baseline[exe]:
            new = sorted(failed ^ baseline[exe])
            return f'refused {name} test {new[0]}'
    return f'SURVIVED {name}'


with ThreadPoolExecutor(int(os.environ.get('CE_SKIP_JOBS', '3'))) as pool:
    results = list(pool.map(probe, targets))
for line in results:
    print(line)
if only:
    sys.exit(0)
survived = {r.split()[1] for r in results if r.startswith('SURVIVED')}
unexpected = sorted(t for t in survived if t.removeprefix('entry:') not in plain)
refused_plain = sorted(e for e in plain if f'entry:{e}' not in survived)
for e in refused_plain:
    print(f'{e} is listed in entries.tsv but was refused: remove it from the list')
bound = [t for t in targets if not t.startswith('entry:')]
print(f'each binding: {len(bound)} skipped one at a time, '
      f'{sum(1 for t in bound if t not in survived)} refused, '
      f'{sum(1 for t in bound if t in survived)} survived, {len(names)-len(bound)} unbound')
print(f'each entry: {len(entries)} facade entries skipped one at a time, '
      f'{len(entries)-len(survived & {f"entry:{e}" for e in entries})} refused, '
      f'{len(plain)} equal to their skip on the whole domain (entries.tsv), '
      f'{len([t for t in unexpected if t.startswith("entry:")])} unexpected survivors')
sys.exit(1 if unexpected or refused_plain else 0)
