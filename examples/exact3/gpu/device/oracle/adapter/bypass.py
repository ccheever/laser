"""Rule R9: the integrated stage must fail when an adapter entry skips K.

Builds a canary copy of the generated K interface in which the result of one
K function, chosen at run time by GD_CANARY, is perturbed (low bit flipped,
bool negated). With GD_CANARY=NAME:out the return value stays and every
byte of the byte buffers NAME fills (gd_poll's dst, gd_reason's text) is
flipped instead, so an adapter that calls K but reads Rust's own data is
seen too (the second audit's B2). Every K function the generated adapter
calls is a canary in turn, and each one with a byte buffer a second time. With that canary active, the adapted crate must change an observed
result: the native traces differ from stock Rust, an integrated test fails,
or a run does not finish. An adapter entry that returned early or answered
from Rust would leave the canary unseen, and this stage fails naming it.
Run after oracle/adapter/run.sh, which generated $S/integrated."""
import json, os, re, subprocess, sys
from pathlib import Path

s = Path(os.environ['S'])
c = s / 'canary'
c.mkdir(exist_ok=True)
abi = (s / 'abi/device.rs').read_text()

# Perturb each wrapper's result through one run-time switch.
names = re.findall(r'^pub fn (gd_\w+)\(', abi, re.M)
out = []
current = None
fills = {}
for line in abi.splitlines():
    m = re.match(r'pub fn (gd_\w+)\((.*)\) ->', line)
    if m:
        current = m.group(1)
        bufs = re.findall(r'(\w+): &mut \[u8\]', m.group(2))
        if bufs:
            fills[current] = bufs
    if current and line.strip() == 'Ok(out_ret)':
        for b in fills.get(current, []):
            out.append(f'    if crate::__picked("{current}:out") {{ for x in {b}.iter_mut() {{ *x ^= 1; }} }}')
        line = line.replace('Ok(out_ret)', f'Ok(crate::__canary("{current}", out_ret))')
        current = None
    out.append(line)
out.append('''
trait Canary { fn canary(self) -> Self; }
impl Canary for bool { fn canary(self) -> Self { !self } }
impl Canary for u8 { fn canary(self) -> Self { self ^ 1 } }
impl Canary for u32 { fn canary(self) -> Self { self ^ 1 } }
impl Canary for u64 { fn canary(self) -> Self { self ^ 1 } }
impl Canary for i64 { fn canary(self) -> Self { self ^ 1 } }
impl Canary for () { fn canary(self) -> Self { self } }
pub(crate) fn __picked(name: &str) -> bool {
    static PICK: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PICK.get_or_init(|| std::env::var("GD_CANARY").unwrap_or_default()) == name
}
pub(crate) fn __canary<T: Canary>(name: &str, x: T) -> T {
    if __picked(name) { x.canary() } else { x }
}
''')
(c / 'device.rs').write_text('\n'.join(out) + '\n')
run = lambda *a, **k: subprocess.run(*a, check=True, **k)
run(['rustc', '--edition', '2021', '--crate-type=rlib', '--crate-name', 'gd_api', str(c / 'device.rs'),
     '-L', f'native={s}', '-l', 'static=gd', '-o', str(c / 'libgd_api.rlib')])

# The K functions the generated adapter calls, found in its sources.
src = ''.join(p.read_text() for p in (s / 'integrated/device/src').rglob('*.rs'))
used = sorted(n for n in set(names) if re.search(r'\b' + n + r'\(', src))
required = [l for l in (x.strip() for x in Path('oracle/adapter/entries.txt').read_text().splitlines()) if l and not l.startswith('#')]
missing = sorted(set(required) - set(used))
assert not missing, f'adapter no longer calls K for {missing}'
assert set(used) == set(required), f'adapter calls K functions not listed in entries.txt: {sorted(set(used) - set(required))}'

env = dict(os.environ, CARGO_TARGET_DIR=str(c / 'target'),
           RUSTFLAGS=f'--extern gd_api={c}/libgd_api.rlib -L dependency={c} -L native={s} -A dead_code -A unused_imports')
built = subprocess.run(['cargo', 'test', '-j1', '--manifest-path', str(s / 'integrated/Cargo.toml'), '--workspace',
                        '--lib', '--tests', '--offline', '--locked', '--no-run', '--message-format=json'],
                       env=env, check=True, stdout=subprocess.PIPE, text=True).stdout
tests = [(m['executable'], str(Path(m['manifest_path']).parent)) for m in map(json.loads, built.splitlines())
         if m.get('reason') == 'compiler-artifact' and m.get('executable') and m['profile']['test']]
assert tests
dev = s / 'integrated/device'
run(['rustc', '--edition=2024', '--crate-name=exact_gpu_device', '--crate-type=rlib', '--extern', f'gd_api={c}/libgd_api.rlib',
     '-L', f'native={s}', '-A', 'dead_code', '-A', 'unused_imports', str(dev / 'src/lib.rs'), '-o', str(c / 'libintegrated.rlib')],
    env=dict(os.environ, CARGO_MANIFEST_DIR=str(dev)))
run(['rustc', '--edition=2021', 'oracle/native.rs', '--extern', f'exact_gpu_device={c}/libintegrated.rlib',
     '-L', f'dependency={c}', '-L', f'native={s}', '-o', str(c / 'native')])
stock = (s / 'native-stock.txt').read_text()

def native(pick):
    r = subprocess.run([str(c / 'native')], env=dict(os.environ, GD_CANARY=pick), stdout=subprocess.PIPE,
                       stderr=subprocess.DEVNULL, text=True, timeout=120)
    return r.returncode == 0 and r.stdout == stock

def suite(pick):
    for t, home in tests:
        try:
            r = subprocess.run([t, '--test-threads=1'], cwd=home, env=dict(os.environ, GD_CANARY=pick, CARGO_MANIFEST_DIR=home),
                               stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=300)
        except subprocess.TimeoutExpired:
            return 'timeout ' + Path(t).name
        if r.returncode:
            return 'failed ' + Path(t).name
    return None

# Control: with no canary the canary build behaves as the real one.
assert native(''), 'canary build differs from stock with no canary'
assert suite('') is None, 'canary build fails with no canary'
picks = used + [n + ':out' for n in used if n in fills]
missed = []
for pick in picks:
    try:
        same = native(pick)
    except subprocess.TimeoutExpired:
        same = False
    if not same:
        print(f'{pick}: detected by the native traces', flush=True)
        continue
    why = suite(pick)
    if why:
        print(f'{pick}: detected, integrated test {why}', flush=True)
    else:
        print(f'{pick}: NOT DETECTED', flush=True)
        missed.append(pick)
print(f'{len(picks) - len(missed)} of {len(picks)} canaries detected: the return values of {len(used)} '
      f'adapter K entries and the filled byte buffers of {len(picks) - len(used)}')
sys.exit(1 if missed else 0)
