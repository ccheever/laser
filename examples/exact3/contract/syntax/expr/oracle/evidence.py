"""Record only completed checks. Recompute the counts from this run."""
from pathlib import Path
import hashlib, json, os, platform, re, subprocess

g = Path(__file__).resolve().parents[1]
def numbers(log, pattern):
    m = re.search(pattern, Path(log+'.log').read_text())
    assert m, (log, pattern)
    return list(map(int, m.groups()))

def pin(key, filename):
    return os.environ.get(key) or (Path(os.environ['KPORT'])/filename).read_text().strip()

approved, sites, residual = numbers('native', r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual')
assert [approved, sites] == numbers('verify', r'LEAN CHECKED .*?(\d+)/(\d+) sites Lean-certified')
assert sites == approved + residual
assert [approved, sites] == numbers('wasm', r'LEAN (\d+)/(\d+)')
passed, total = numbers('parity', r'(\d+)/(\d+) passed')
assert total == passed and total > 0
count, = numbers('wasm', r'(\d+) wasm observations')
grammar, = numbers('wasm', r'(\d+) wasm grammar cases')
surface, = numbers('wasm', r'(\d+) wasm surface cases')
seeded, = numbers('wasm', r'(\d+) wasm seeded cases')
assert seeded == len(Path('seeded.out').read_text().splitlines()) == 1016
assert grammar == len(Path('grammar.out').read_text().splitlines())
assert surface == len(Path('surface.out').read_text().splitlines())
look = Path('vectors.txt').read_text().splitlines()
assert count == sum(len(bytes.fromhex(line.split(' ')[2]))*5 for line in look)
negative = Path('negative.log').read_text().splitlines()
assert negative and all('refused by' in line for line in negative)

results = {'contract-syntax':0, 'contract-validate':0}
for line in Path('integrated.log').read_text().splitlines():
    if line.lstrip().startswith(('Running ', 'Doc-tests ')):
        package = 'contract-validate' if 'contract-validate/' in line or 'contract_validate' in line or 'allowlist_regressions.rs' in line else 'contract-syntax'
    if line.startswith('test result:'):
        m = re.match(r'test result: ok\. (\d+) passed; 0 failed; 0 ignored;', line)
        assert m, line
        results[package] += int(m[1])
assert results == {'contract-syntax':167,'contract-validate':1}, results
hashes = {n:hashlib.sha256(Path(n).read_bytes()).hexdigest() for n in
          ('joined.lsrk','tests.lsrk','vectors.txt','grammar.out','surface.out','seeded.out')}
commands = [line.replace('"$LASER"','laser').replace('"$here/','"').split(' >')[0]
            for line in (g/'check.sh').read_text().splitlines() if line.startswith('"$LASER"')][:3]
data = dict(compiler_pin=pin('K_PIN','compiler-pin'), exact3_pin=pin('EXACT3_PIN','exact3-pin'),
    rustc=subprocess.check_output(['rustc','--version'],text=True).strip(), host=platform.platform(),
    hashes=hashes, command='./check.sh', rungs={
      '1':dict(commands=commands, approved=approved, sites=sites, residual=residual),
      '2':dict(commands=['cargo build --offline --locked --release -p contract-syntax',
          './grammar < oracle/grammar.txt','./grammar < oracle/surface.txt',
          'python3 oracle/inputs.py | ./vectors','laser test tests.lsrk',
          'node oracle/wasm.js','python3 oracle/mutate.py'],
          tests=passed, lookahead_inputs=len(look), unique_streams=len(set(look)),
          wasm_observations=count, wasm_extra=seeded, grammar=grammar, surface=surface,
          private_tests=passed-grammar-surface-len(set(look)), batched_faults=negative),
      '3':dict(commands=['python3 oracle/adapter/install.py',
          'cargo test --offline --locked --no-fail-fast -p contract-syntax -p contract-validate'],
          passed=results)})
(g/'evidence.json').write_text(json.dumps(data,indent=2)+'\n')
