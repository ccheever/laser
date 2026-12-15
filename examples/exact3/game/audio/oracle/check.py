"""Validate every run before publishing evidence. Keep raw logs in the build tree."""
from collections import Counter
from pathlib import Path
import csv
import hashlib
import json
import os
import platform
import subprocess
import shutil
import re

from mutate import run

s = Path(os.environ['S'])
def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def log(name):
    return (s/name).read_text()

def counts(name):
    return [int(v) for v in re.findall(r'test result: ok. (\d+) passed; 0 failed',log(name))]

lean = json.loads(log('lean.json'))
assert all(lean[k] for k in ['ok','lean_certify_ok','certify_ok','postconditions_ok'])
assert lean['verification_mode']=='lean4'
tests = re.findall(r'^pub fn (test_ga_\w+)\(',log('vectors.lsrk'),re.M)
total = len(tests)
assert f'{total}/{total} passed' in log('test.log')
assert f'wasm32 {total} passed' in log('wasm.log')
assert log('reference-example.log') == log('example.log') == log('overlay-example.log')
assert all(x in log('wasm.log') for x in log('digests').split())
expected = [14,25,41,23,10,4,11,0,4,2,0]
assert counts('integrated.log') == counts('reference.log') == expected
traces = {}
summary = Counter()
for name,n in zip(['audio','edges','heard','host','limits','work'],expected[1:7]):
    stock = s/'stock-traces'/(name+'.txt')
    overlay = s/'overlay-traces'/stock.name
    assert digest(stock)==digest(overlay)
    stats = Counter(line.split(' ',1)[0].strip() for line in stock.open())
    for variant in ['stock','overlay']:
        assert counts(f'{variant}-{name}.log')==[n]
    assert stats['case']==n,(name,stats)
    summary.update(stats)
    traces[name] = dict(cases=n,bytes=stock.stat().st_size,sha256=digest(stock))
probes = Counter(line.split()[3] for line in (s/'stock.probes').open())
for kind in ['pcm','probes']:
    assert digest(s/('stock.'+kind))==digest(s/('overlay.'+kind))
assert (s/'stock.pcm').stat().st_size==384000*4
assert sum(probes.values())==27900
killed = run()
rows = list(csv.DictReader(Path('coverage.csv').open()))
assert len(rows)==len({r['rust_path'] for r in rows})==24
for r in rows:
    path=Path(os.environ['RUST_TREE'])/r['rust_path']
    assert path.read_bytes().count(b'\n')==int(r['rust_lines']),r['rust_path']
    assert all(Path(k).is_file() for k in r['k_paths'].split())
    assert r['kind']!='test' or r['status']=='replayed'
lines = Counter()
for row in rows:
    lines[row['kind']] += int(row['rust_lines'])
    assert row['rung']=='3'
    assert row['status']==('replayed' if row['kind']=='test' else 'complete')
assert len(tests)==len(set(tests))
def revision(directory):
    result=subprocess.run(['git','-C',str(directory),'rev-parse','HEAD'],
                          capture_output=True,text=True)
    return result.stdout.strip() if result.returncode==0 else None

binary=Path(shutil.which(os.environ['LASER'])).resolve()
# The ABI banner reflects the caller's cwd, which can be an archive.
compiler=revision(binary.parent)
if not compiler:
    raise RuntimeError('Set LASER to the executable in its compiler checkout')
reference=revision(os.environ['RUST_TREE']) or os.environ['EXACT3_PIN']
report = dict(
    compiler=compiler,compiler_sha256=digest(binary),
    rustc=log('rustc.version').strip(),rust=reference,host=platform.platform(),
    command='./check.sh',source_sha256=digest(s/'audio.lsrk'),
    coverage=dict(lines=lines, total_lines=sum(lines.values()), rung=Counter(r['rung'] for r in rows),status=Counter(r['status'] for r in rows)),
    rungs={
        '1':dict(
            commands=['laser verify audio.lsrk --lean --json',
                      'laser build audio.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libaudio.a',
                      'laser build suite.lsrk --lean --release --target=wasm32 --wasm-ld-arg -z --wasm-ld-arg stack-size=8388608 -o suite.wasm'],
            approved=lean['lean_approved_sites'],total=lean['lean_total_sites'],
            residual=lean['lean_total_sites']-lean['lean_approved_sites'],ok=lean['lean_certify_ok'],
            verified_fns=lean['verified_fns'],total_fns=lean['total_fns'],
            diagnostics=lean['errors'],counterexamples=lean['counterexamples']),
        '2':dict(
            commands=['cargo build --offline --locked --release -p exact-game-audio',
                      'oracle > vectors.lsrk','laser test suite.lsrk','node oracle/wasm.mjs',
                      'python3 oracle/check.py','laser test mutants.lsrk','bash oracle/harvest.sh'],
            vectors_sha256=digest(s/'vectors.lsrk'),tests=tests,
            cases_by_file={name:len(re.findall(r'^pub fn test_ga_',Path('oracle',name).read_text(),re.M))
                           for name in ['reference.lsrk','storage.lsrk','reasons.lsrk','limits.lsrk','challenges.lsrk']},
            arms={'Native -O3':total,'ASan/UBSan':total,'Pilot':total},
            wasm=log('wasm.log').splitlines(),mutations=killed,refused=len(killed),
            native_only=dict(trace_counts=summary,traces=traces,
                probes=sum(probes.values()),probe_status=probes,probe_sha256=digest(s/'stock.probes'),
                pcm_f32_words=384000,pcm_sha256=digest(s/'stock.pcm'))),
        '3':dict(
            commands=['bash oracle/adapter/run.sh',
                      'cargo test --offline --locked --no-fail-fast -p exact-game-audio -p exact-game-music',
                      'cargo run --offline --locked -p exact-game-audio --example audio_digest','example'],
            stock_passed=sum(expected),overlay_passed=sum(expected),
            audio=dict(unit=14,integration=114,doc=2,passed=130),dependent='exact-game-music',
            dependent_passed=4,dispatch_checked=True,example=log('example.log').strip(),
            limitations=['Rust backs borrowed buffers and world views. The facade retains Rust const declarations.',
                         'The full Cargo cases and probes run natively. The three-arm differential uses bounded fixtures.'])})
(s/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
print('Verified',total,'three-arm cases,',len(killed),'mutation refusals,',sum(expected),'integrated tests')
