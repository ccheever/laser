"""Generate K checks from the sample words of the Rust engine calls."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys


def kernel():
    # Keep the viewport group's production order and additional selected
    # state constants. No types or algorithms are transcribed here.
    return subprocess.check_output([sys.executable, '-B', '-c', '''
import sys
sys.path.insert(0, 'oracle')
from pathlib import Path
import link
print("\\n".join(Path(p).read_text() for p in Path("join.list").read_text().splitlines()))
print(link.deps())
'''], cwd='../viewport', text=True)


def encode(items):
    return 'b"' + ''.join('\\x%02x' % byte for item in items for byte in item.to_bytes(4, 'little')) + '"'


def vectors(paths):
    rows = []
    observed = {}
    for path in paths:
        for line in path.read_text().splitlines():
            case, op, inp, old, verdict, new, before, after, first, last = line.split('\t')
            x, y = json.loads(old if op == '4' else inp), json.loads(new)
            assert len(x) == len(y) == 55 and int(op) in range(5)
            observed.setdefault(case, set()).add(int(op))
            for words, output in [(x, first), (y, last)]:
                result = json.loads(output)
                assert len(result) == 4
                rows.extend([*words[7:10], *result])
    assert rows and len(rows) % 14 == 0
    return rows, {k: sorted(v) for k, v in observed.items()}


def generate(data):
    code = Path('oracle/sample.lsrk').read_text()
    n = 0
    for start in range(0, len(data), 7 * 64):
        sample = encode(data[start:start+7*64])
        code += f'\n@export_abi\nfn test_ce_geometry_{n}() -> bool:\n\treturn ce_geometry_sample({sample})\n'
        n += 1
    return code, n


def run(work, paths):
    data, observed = vectors(paths)
    probes, n = generate(data)
    source = kernel()
    laser = os.environ['LASER']
    path = work / 'geometry.lsrk'
    path.write_text(source + probes)
    cmd = [laser, 'test', path.name, '--json', '--native-timeout-ms', '3600000']
    checks = json.loads(subprocess.check_output(cmd, cwd=work, text=True))
    assert checks['ok'] and checks['passed'] == n
    assert [(e['path'], e['status']) for e in checks['entries']] == [(path.name, 'complete')]
    wasm = path.with_suffix('.wasm')
    build = [laser, 'build', path.name, '--target=wasm32', '--release', '--lean', '-o', wasm.name]
    log = subprocess.check_output(build, cwd=work, text=True)
    assert 'LEAN' in log
    wasm_count = int(subprocess.check_output(['node', '../oracle/wasm_test.js', wasm], text=True))
    assert wasm_count == n
    original = Path('../viewport/sample.lsrk').read_text()
    assert source.count(original) == 1 and original.count('dst[0]=w\n') == 1
    mutant = source.replace(original, original.replace('dst[0]=w\n', 'dst[0]=h\n'))
    path.write_text(mutant + probes)
    try:
        negative = subprocess.run(cmd, cwd=work, capture_output=True, text=True)
        result = json.loads(negative.stdout)
        assert negative.returncode == 1 and not result['ok'] and result['failed'] > 0
        assert result['entries'][0]['status'] == 'complete'
    finally:
        path.write_text(source + probes)
    return dict(commands=['laser ' + ' '.join(x[1:]) for x in (cmd, build)] +
                         ['node ../oracle/wasm_test.js geometry.wasm', 'repeat with width replaced by height'],
                source=hashlib.sha256(path.read_bytes()).hexdigest(), cases=observed, comparisons=len(data)//7,
                tests=n, wasm_tests=wasm_count, arms=['Native -O3', 'ASan/UBSan', 'Pilot'],
                mutated_failures=result['failed'])
