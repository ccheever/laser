"""Summarize only completed checks. Incomplete Pilot runs stay visible."""
from pathlib import Path
import lzma,json,os,platform,re,hashlib
from shard import split,s
def read(file):
    return (s/file).read_text()
def count(data,regex):
    return sum(map(int,re.findall(regex,data)))
def passed(file):
    return count(read(file),r'(\d+)/\d+ passed')
def tests(data):
    return count(data,r'test result: (?:ok|FAILED). (\d+) passed')
def outcomes(data):
    # Names from the lines libtest starts for each test, failures from its
    # closing list: a child process's output may land between a test's
    # name and its "ok".
    failed={n for block in re.findall(r'(?m)^failures:\n((?:    \S+\n)+)',data) for n in block.split()}
    ignored=set(re.findall(r'(?m)^test (\S+) \.\.\. ignored',data))
    return sorted((n,'FAILED' if n in failed else 'ignored' if n in ignored else 'ok') for n in re.findall(r'(?m)^test (\S+) \.\.\. ',data))
def sha(name):
    return hashlib.sha256((s/name).read_bytes()).hexdigest()
def load(key):
    return json.loads(read(key+'.json'))
a,n,r=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual',read('build.log')).groups())
assert a+r==n and 'PROVED' in read('verify.log').splitlines()[0] and 'LEAN_CUTPOINT_FAIL' not in read('verify.log')
wire=load('wire')
ordinary=load('validation')
large=load('large')
scenes=sum(load(f'scenes{i}')['passed'] for i in range(2))
all_arms=wire['passed']+ordinary['passed']+len(large['whole'])+scenes
total=sum(1 for _ in split())
expected={i for i,(k,pkt) in enumerate(split()) if k in (3,7) and len(pkt)>10000}
assert expected and expected=={r['vector'] for r in large['whole']}
assert large['passed']==len(expected) and all_arms==total
files=Path('oracle/committed')
for file in files.rglob('*.xz'):
    assert lzma.decompress(file.read_bytes())==(s/file.relative_to(files).with_suffix('')).read_bytes(),file
# Every refusal code has a witness: a vector ID, or a direct test for a
# code no public input can reach. Counts come from this run's file.
witnesses=[line.split('\t') for line in read('refusals.tsv').splitlines()[1:]]
assert witnesses and all(len(w)==2 and w[1] for w in witnesses)
public=sum(w[1].isdigit() for w in witnesses)
private=[w for w in witnesses if not w[1].isdigit()]
assert all(f'pub fn {w[1]}()' in read('device.lsrk') for w in private)
assert '50000 refusals in 16 MiB, 0 retained words' in read('stress.log')
# Rule R11: at least a million generated inputs per codec entry point.
generated=[int(x) for x in re.findall(r'mode \d: (\d+) generated inputs, \d+ accepted, 0 mismatches',read('fuzz.log'))]
assert len(generated)==3 and min(generated)>=1000000
assert passed('direct.log')==count(read('wasm.log'),r'(\d+) wasm tests')>0
assert not any(group['failed'] for group in (wire,ordinary,large))
assert f'{total} vectors, 0 mismatches' in read('play.log')
assert 'all vectors, sessions and schemas agree' in read('forced-result')
assert f'{total} wasm vectors' in read('wasm.log')
sessions=count(read('record.log'),r'(\d+) recorder sessions')
assert sessions and f'{sessions} wasm sessions' in read('wasm.log')
mutations=[line for line in read('mutations.log').splitlines() if line.startswith('killed ')]
attempted=count(read('mutations.log'),r'(?m)^attempted (\d+)$')
assert mutations and len(mutations)==attempted
device,web=read('adapter.log').split('Running unittests src/lib.rs (')[-2:]
# The stock suites are the control: each test has the same outcome, by name.
stock_failed=[n for n,o in outcomes(read('stock.log'))+outcomes(read('stock-web.log')) if o=='FAILED']
assert outcomes(device)==outcomes(read('stock.log')) and outcomes(web)==outcomes(read('stock-web.log')), 'integrated outcomes differ from the stock control'
assert tests(device)==tests(read('stock.log'))>0 and tests(web)==tests(read('stock-web.log'))>0
assert read('native-stock.txt')==read('native-adapted.txt')
assert read('large-stock.txt')==read('large-adapted.txt') and len(read('large-stock.txt').splitlines())==3
detected,canaries,entries,filled=map(int,re.search(r'(\d+) of (\d+) canaries detected: the return values of (\d+) adapter K entries and the filled byte buffers of (\d+)',read('bypass.log')).groups())
assert detected==canaries==entries+filled and entries>0 and filled>0 and 'NOT DETECTED' not in read('bypass.log')
# The published K forms (EXPORTS.md), checked by shared/check.sh.
published=[l for l in read('shared.log').splitlines() if re.match(r'(generated pushes are current|\d+ of \d+ shared tests passed|Lean |commands: |grow and cancel: |handles: |type boundaries: |handle values: |keys: )',l)]
assert sum('shared tests passed' in l for l in published)==2 and all(any(l.startswith(p) for l in published) for p in ('generated pushes are current','commands: ','grow and cancel: ','handles: ','type boundaries: ','handle values: ','keys: '))
result=dict(compiler=read('run-pin').strip(),compiler_sha256=read('tools.sha256').split()[0],rustc=read('rustc').strip(),exact3=read('exact-pin').strip(),
    host=platform.platform(),command='./check.sh',
    rung1=dict(commands=['bash oracle/check-native.sh','laser verify device.lsrk --lean --target=native64',
        'laser build device.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libgd.a'],
        approved=a,residual=r,sites=n,source_sha256=sha('device.lsrk')),
    rung2=dict(commands=['cargo test --locked --offline --manifest-path $R/Cargo.toml',
        'python3 oracle/harvest.py','vectors-bin','metrics; life; codec; fuzz; frames; play; compact; record; stress; size; file_failures',
        'bash oracle/forced.sh','laser test {device,browser,session}.lsrk --target=native64 --pilot-fuel 60000000',
        'python3 oracle/arms.py {wire,validation,large}','PARTS=2 PART={0,1} python3 oracle/scenes.py',
        'python3 oracle/mutate.py','laser build device.lsrk --target=wasm32 --release --lean -o device.wasm','node oracle/wasm.js'],
        reference_tests=tests(read('stock.log')),reference_failures=stock_failed,capture_tests=tests(read('harvest.log')),
        vector_sha256=sha('vectors'),cases_sha256=sha('cases.tsv'),trace_rows=len(read('cases.tsv').splitlines()),
        native_vectors=total,forced_asan_ubsan_vectors=total,three_arm_vectors=all_arms,
        wire_life_format=wire,regular_validation=ordinary,scenes=scenes,large_validation=large,
        wasm_vectors=total,wasm_tests=count(read('wasm.log'),r'(\d+) wasm tests'),
        direct_tests=passed('direct.log'),three_arm_files=passed('browser.log')-passed('direct.log'),
        three_arm_sessions=count(read('record.log'),r'(\d+) recorder sessions') if passed('session.log')==passed('direct.log')+1 else 0,
        file_traces=count(read('file_failures.log'),r'(\d+) matched file traces'),extra_native=[read(x+'.log').strip() for x in ('metrics','life','codec')],
        generated_codec=read('fuzz.log').splitlines(),
        refusals=dict(public_vectors=public,direct_private=len(private)),storage=read('stress.log').splitlines(),
        mutations_refused=len(mutations),mutation_results=mutations),
    rung3=dict(commands=['bash oracle/adapter/run.sh','bash oracle/adapter/native.sh','python3 oracle/adapter/bypass.py'],
        k_entries_detected_when_perturbed=f'{detected} of {canaries}: return values of {entries} entries and byte buffers of {filled}',
        device_tests=tests(device),dependent='exact-gpu-web-fixture',dependent_tests=tests(web),
        extra_native_callback_traces=read('native-stock.txt').count('== trace '),
        large_frames=[l[:l.index(':')]+': '+l.split(': ')[1].split(' ')[0] for l in read('large-adapted.txt').splitlines()],
        exclusions='Private Rust tests, injected faults, Rust table projections and host operations remain. See coverage.csv.'),
    sweeps=dict(command='python3 oracle/sweeps.py',ledger='mutation-sweeps.tsv',current=read('sweeps.log').splitlines()),
    published=dict(command='bash shared/check.sh',files=['shared/handle.lsrk','shared/shader_key.lsrk','shared/command.lsrk'],results=published))
(s/'evidence.json').write_text(json.dumps(result,indent=2)+'\n')
print(f"{all_arms}/{total} whole three-arm vectors, {len(mutations)} mutations refused")
print(f"{len(large['whole'])} full-size large Pilot jobs passed")
print(s/'evidence.json')
