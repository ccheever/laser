"""Check the standalone timer module against the production ROM and the Rust replay."""
import hashlib, json, os, re, struct, subprocess, sys
from pathlib import Path

here = Path(__file__).resolve().parent
os.chdir(here)
laser = os.environ['LASER']
vectors = Path('../oracle/values.bin').read_bytes()
offset = 0
limits = []
while offset < len(vectors):
    op, n, m = struct.unpack_from('<III', vectors, offset)
    offset += 12 + n
    if op == 7:
        assert n == 0 and m == 4
        limits.append(struct.unpack_from('<I', vectors, offset)[0])
    offset += m
assert offset == len(vectors)
expected, = limits
rom, = re.findall(r'^const PA_TIMER_FIRE_LIMIT: u32=(\d+)$', Path('../lib.lsrk').read_text(), re.M)
value = subprocess.check_output([laser, 'run', 'timer.lsrk', '--entry', 'pa_timer_fire_limit'], text=True)
assert int(value) == expected == int(rom), (value, expected, rom)
if '--fast' in sys.argv:
    sys.exit(0)

report = json.loads(subprocess.check_output([laser, 'test', 'timer_tests.lsrk', '--json']))
entry, = report['entries']
assert report['ok'] and report['passed'] and entry['status'] == 'complete'
assert entry['path'] == 'timer_tests.lsrk' and all(t['status'] == 'passed' for t in entry['tests'])
assert set(report['arms']) == {'native-o3', 'native-asan-ubsan', 'pilot'}
print('pa_timer_fire_limit', expected, report['arms'])

pin = os.environ.get('K_PIN') or os.environ.get('LASER_PIN')
if pin:
    key = hashlib.sha256(pin.encode())
    for name in ['timer.lsrk', 'timer_tests.lsrk', 'check.py', '../lib.lsrk', '../oracle/values.bin']:
        key.update(hashlib.sha256(Path(name).read_bytes()).digest())
    if '--sweep' in sys.argv:
        print(key.hexdigest())
    else:
        assert key.hexdigest() == Path('sweep.sha256').read_text().strip(), 'stale timer sweep'
