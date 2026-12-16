"""Skip one K binding at a time and require the check to notice (R9; audit round 3, R5).

A facade that answers a public function in Rust never calls, or ignores,
the binding behind it, so skipping that binding changes nothing. For each
generated binding, with CE_SKIP naming it:

1. the observed workload (the release `observe` binary that produced the
   33,688-row comparison) must exit nonzero or write a different vector, or
2. failing that, one of the facade's test executables must fail.

A binding that passes both is reported as SURVIVED and the check fails.
Bindings the facade does not use are listed with their reason in
oracle/adapter/unbound.tsv. Such a binding must not occur in the facade,
and every other binding must be refused.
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
unbound = {}
for line in Path('oracle/adapter/unbound.tsv').read_text().splitlines()[1:]:
    pattern, reason = line.split('\t')
    unbound[pattern] = reason
facade = '\n'.join((Path('oracle/adapter') / f).read_text() for f in
                   ('bridge.rs', 'handles.rs', 'redirect.rs', 'strings.rs', 'lists.rs', 'expressions.rs'))
used = set(re.findall(r'\bk::(\w+)', facade)) | set(re.findall(r'\bredirect::(\w+)', facade))


def excluded(name):
    return next((p for p in unbound if re.fullmatch(p, name)), None)


for name in names:
    if excluded(name):
        assert name not in used, f'{name} is listed as unbound but the facade calls it'
targets = [n for n in names if not excluded(n)]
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
        if r.returncode != 0:
            failed = re.findall(r'^test (\S+) \.\.\. FAILED', r.stdout, re.M)
            return f'refused {name} test {failed[0] if failed else Path(exe).name}'
    return f'SURVIVED {name}'


with ThreadPoolExecutor(int(os.environ.get('CE_SKIP_JOBS', '3'))) as pool:
    results = list(pool.map(probe, targets))
for line in results:
    print(line)
survivors = [r for r in results if r.startswith('SURVIVED')]
print(f'each binding: {len(targets)} skipped one at a time, {len(targets)-len(survivors)} refused, '
      f'{len(survivors)} survived, {len(names)-len(targets)} unbound')
sys.exit(1 if survivors else 0)
