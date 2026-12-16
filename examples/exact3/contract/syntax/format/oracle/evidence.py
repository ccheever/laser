"""Fail closed on partial runs, including compiler errors and timeouts."""
from pathlib import Path
import collections, json, os, platform, re, subprocess

def read(name):
    return Path(name).read_text()

def run(*args):
    return subprocess.check_output(args,text=True).strip()

def arm(name,source,tests,expected):
    a=json.loads(read(name+'.json'))
    assert not a['entry_errors'] and not a['fuel_exhausted']
    assert set(a['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    e,=a['entries']
    assert e['path']==source+'.lsrk' and e['status']=='complete'
    assert a['ok']==(expected=='passed') and a[expected]==len(e['tests'])==len(tests)>0
    assert sorted(tests)==sorted(t['name'] for t in e['tests'] if t['status']==expected)
    return a

tests=read('suite.txt').splitlines()
test=arm("test","cases",tests,"passed")
seeds=read('seeds.txt').splitlines()
fault=arm("fault","fault",['test_cs_fault_'+str(i) for i in range(len(seeds))],"failed")
assert read('wasm.result').strip()==f"{len(tests)} Wasm tests passed"
assert read('fuzz.log').startswith("1000000 token, block and projection comparisons")
approved,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',read('verify.log')).groups())
version=run(os.environ["LASER"],"--version")
pin=re.search(r'git=(\w+)',version)[1]
assert pin==os.environ['LASER_PIN']
counts=collections.Counter(x.split('\t')[0] for x in read("vectors.tsv").splitlines())
assert counts['test']>0
def passed(path):
    return sum(map(int,re.findall(r'test result: ok. (\d+) passed; 0 failed;',read(path))))
assert passed('integrated.log')>0 and passed('probe.log')>0
for line in read('vectors.tsv').splitlines():
    if line.startswith('test\t'):
        assert 'test fmt::'+line.split('\t')[1]+' ... ok' in read('integrated.log'),line
assert 'Running tests/allowlist_regressions.rs' in read('integrated.log')
entries=read('entries.txt').splitlines()
assert entries and read('bypass.log').splitlines()==['refused '+e for e in entries]
report=dict(compiler=pin,exact3=os.environ["EXACT3_PIN"],rustc=run("rustc","--version"),host=platform.platform(),
 rung1=dict(command="laser verify graph.lsrk --lean and release builds native64, wasm32",approved=approved,residual=total-approved),
 rung2=dict(command="laser test cases.lsrk --json --pilot-fuel 200000000 --native-timeout-ms 3600000",
            arms=test["arms"],tests=test["passed"],harvest=counts,wasm=len(tests),
            negative_command="laser test fault.lsrk --json --pilot-fuel 200000000 --native-timeout-ms 3600000",
            refused=fault['failed'],mutations=seeds,native_fuzz=read('fuzz.log').strip()),
 rung3=dict(command="cargo test --offline --locked --no-fail-fast -p contract-syntax -p contract-validate",
            passed=passed('integrated.log'),formatter_probes=passed('probe.log'),refused_bypasses=len(entries),entries=entries,
            scope="fmt, fmt_slate and origin replaced. Parser and normalization supplied by the Rust crate."))
Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
