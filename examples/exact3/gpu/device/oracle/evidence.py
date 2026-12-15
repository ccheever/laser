"""Summarize only completed checks. Incomplete Pilot runs stay visible."""
from pathlib import Path
import json,os,platform,re,hashlib
from shard import split,s
def read(file):
    return (s/file).read_text()
def count(data,regex):
    return sum(map(int,re.findall(regex,data)))
def passed(file):
    return count(read(file),r'(\d+)/\d+ passed')
def tests(data):
    return count(data,r'test result: ok. (\d+) passed')
def sha(name):
    return hashlib.sha256((s/name).read_bytes()).hexdigest()
def load(key):
    return json.loads(read(key+'.json'))
a,n,r=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual',read('build.log')).groups())
assert a+r==n and 'CHECKED' in read('verify.log')
wire=load('wire')
ordinary=load('validation')
large=load('large')
scenes=sum(load(f'scenes{i}')['passed'] for i in range(3))
all_arms=wire['passed']+ordinary['passed']+large['passed']+scenes
total=sum(1 for _ in split())
assert all_arms+len(large.get('incomplete',[]))==total
assert not any(group['failed'] for group in (wire,ordinary,large))
assert f'{total} vectors, 0 mismatches' in read('play.log')
assert 'all vectors, sessions and schemas agree' in read('forced-result')
assert f'{total} wasm vectors' in read('wasm.log')
assert '96 wasm sessions' in read('wasm.log')
mutations=[line for line in read('mutations.log').splitlines() if line.startswith('killed ')]
assert len(mutations)==28
device,web=read('adapter.log').split('Running unittests src/lib.rs (')[-2:]
assert tests(device)==tests(read('stock.log'))==94 and tests(web)==2
assert read('native-stock.txt')==read('native-adapted.txt')
result=dict(compiler=read('run-pin').strip(),exact3=read('exact-pin').strip(),
    host=platform.platform(),command='./check.sh',
    rung1=dict(commands=['bash oracle/check-native.sh','laser verify device.lsrk --lean --target=native64',
        'laser build device.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libgd.a'],
        approved=a,residual=r,sites=n,postconditions=0,source_sha256=sha('device.lsrk')),
    rung2=dict(commands=['cargo test --locked --offline --manifest-path $R/Cargo.toml',
        'python3 oracle/harvest.py','vectors-bin','metrics; life; codec; frames; play; compact; record; size; file_failures',
        'bash oracle/forced.sh','laser test {device,browser,session}.lsrk --target=native64',
        'python3 oracle/arms.py {wire,validation,large}','PARTS=3 PART={0,1,2} python3 oracle/scenes.py',
        'python3 oracle/mutate.py','laser build device.lsrk --target=wasm32 --release --lean -o device.wasm','node oracle/wasm.js'],
        reference_tests=tests(read('stock.log')),capture_tests=tests(read('harvest.log')),
        vector_sha256=sha('vectors'),cases_sha256=sha('cases.tsv'),trace_rows=len(read('cases.tsv').splitlines()),
        native_vectors=total,forced_asan_ubsan_vectors=total,three_arm_vectors=all_arms,
        wire_life_format=wire,regular_validation=ordinary,scenes=scenes,large_validation=large,
        wasm_vectors=total,wasm_tests=count(read('wasm.log'),r'(\d+) wasm tests'),
        direct_tests=passed('direct.log'),three_arm_files=passed('browser.log')-passed('direct.log'),
        three_arm_sessions=count(read('record.log'),r'(\d+) recorder sessions') if passed('session.log')==passed('direct.log')+1 else 0,
        file_traces=count(read('file_failures.log'),r'(\d+) matched file traces'),extra_native=[read(x+'.log').strip() for x in ('metrics','life','codec')],
        mutations_refused=len(mutations),mutation_results=mutations),
    rung3=dict(commands=['bash oracle/adapter/run.sh','bash oracle/adapter/native.sh'],
        device_tests=tests(device),dependent='exact-gpu-web-fixture',dependent_tests=tests(web),
        extra_native_callback_traces=len(read('native-stock.txt').splitlines()),
        exclusions='Private Rust tests, injected faults, Rust table projections and host operations remain. See coverage.csv.'))
Path('evidence.json').write_text(json.dumps(result,indent=2)+'\n')
print(f"{all_arms}/{total} three-arm vectors, {len(mutations)} mutations refused")
if all_arms!=total:
    raise SystemExit('Incomplete three-arm replay. See evidence.json and lane BLOCKERS.md.')
