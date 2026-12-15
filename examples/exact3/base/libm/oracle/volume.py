"""Validate completed stream logs against the checked-in code and coverage."""
import csv
import hashlib
import json
import re
import sys
from pathlib import Path

rows = list(csv.DictReader(open('coverage.csv')))
functions = {r['rust_path'].split('::')[-1] + ('f' if 'f32::' in r['rust_path'] else ''): r
             for r in rows}
files = {p.name: p.read_text() for p in sorted(Path('.').glob('*.lsrk'))}
evidence = json.loads(Path('evidence.json').read_text())
report = {k: evidence[k] for k in ('compiler_pin', 'rust_pin', 'libm', 'host', 'sha256')}
assert report['sha256'] == hashlib.sha256('\n'.join(files.values()).encode()).hexdigest()
target = 200_000_000
pilot_count = 65_536
report.update(seed='0x12480016', requested_per_function=target, pilot_complete=pilot_count == target,
              commands=['./check.sh volume 200000000', './check.sh pilot 65536'],
              matched_per_function={'optimized': target, 'forced_asan_ubsan': target,
                                    'wasm32': target, 'pilot': pilot_count})
native, wasm, platform = set(), set(), {}
pilot = {n: 0 for n in functions}
seconds = 0
for arg in sys.argv[1:]:
    folder, *lines = Path(arg).read_text().splitlines()
    # Early, independently built subsets must contain the same complete K
    # files as the final module. Ignore blank lines at the end of a file.
    source = (Path(folder) / 'scalar.lsrk').read_text()
    included = [f for f, text in files.items() if text.rstrip() in source]
    assert source.splitlines() and ''.join(source.split()) == ''.join(
        ''.join(files[f].split()) for f in included)
    for line in filter(None, lines):
        kind, *fields = line.split()
        if kind == 'pilot':
            offset, count, group, elapsed = fields
            assert int(count) == 8192
            seconds += float(elapsed)
            names = group.split(',')
            for name in names:
                assert pilot[name] == int(offset)
                pilot[name] += int(count)
        elif kind == 'wasm':
            name, count = fields
            assert int(count) == target and name in native and name not in wasm
            names = [name]
            wasm.add(name)
        else:
            name = kind
            names = [name]
            assert int(fields[0]) == target and name not in native
            native.add(name)
            if functions[name]['rust_path'].startswith('libm::'):
                diff, numeric = map(int, fields[1:3])
                assert 0 <= numeric <= diff <= target
                first = None
                if diff:
                    x, y, z, want, got = re.findall('[0-9a-f]+', line.split('Some(')[1])
                    first = dict(words=[x,y,z], libm=want, platform=got)
                platform[name] = dict(different=diff, excluding_nan_pairs=numeric, first_hex=first)
        for name in names:
            assert all(f in included for f in functions[name]['k_paths'].split()), (name, included)
assert native == wasm == set(functions), set(functions)-wasm
assert set(pilot.values()) == {pilot_count}, pilot
report.update(functions=list(functions), pilot_test_seconds=round(seconds, 3),
              platform={n: platform[n] for n in functions if n in platform})
Path('volume.json').write_text(json.dumps(report, indent=2)+'\n')
print(len(native), 'functions,', len(platform), 'platform comparisons')
