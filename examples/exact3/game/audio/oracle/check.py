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
from sweep import verify as sweep_verify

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
expected = counts('reference.log')
assert counts('integrated.log') == expected and expected
# Cargo emits one summary for each listed target, including empty doctests.
targets = re.findall(r'^ +(?:Running|Doc-tests) (.*)$', log('reference.log'),re.M)
assert len(targets)==len(expected)
def suite(what):
    return sum(n for target,n in zip(targets,expected) if what in target)
def unit(crate):
    return sum(n for target,n in zip(targets,expected)
               if target.startswith('unittests ') and '/'+crate+'-' in target)
def docs(crate):
    return sum(n for target,n in zip(targets,expected) if target==crate)
audio_unit = unit('exact_game_audio')
audio_doc = docs('exact_game_audio')
music = suite('tests/music.rs')+unit('exact_game_music')+docs('exact_game_music')
assert audio_unit and music
traces = {}
summary = Counter()
for name in ['audio','edges','heard','host','limits','work']:
    n = suite('tests/'+name+'.rs')
    assert n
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
words=(s/'stock.pcm').stat().st_size//4
assert words and probes
assert (s/'stock.pcm').stat().st_size%4==0
assert summary['case']+audio_unit+audio_doc+music==sum(expected)
profiles={}
for profile in ['debug','release']:
    assert log(f'stock-{profile}.profile')==log(f'overlay-{profile}.profile')
    profiles[profile]=Counter(line.split()[0] for line in log(f'stock-{profile}.profile').splitlines())
    assert all(profiles[profile][k] for k in ('facts','counter','cross','rms'))
generated={}
for line in log('generated.log').splitlines():
    name,n,ok,failed=line.split()
    assert int(n)>=1_000_000 and int(ok)+int(failed)==int(n) and min(int(ok),int(failed))>0
    generated[name]=dict(inputs=int(n),ok=int(ok),refused=int(failed))
assert set(generated)=={'decode','decode_into','decode_seeded','Audio::decode','Audio::decode_plain','Audio::decode_seeded','Commands::from_delivery'}
bypasses=log('bypass/rejected').splitlines()
entries = [line.split()[0] for line in bypasses]
required = log('bypass/required').splitlines()
assert sorted(entries) == sorted(required) and required
assert {'ga_wire','ga_ledger_apply','ga_ring_push','ga_facts','ga_count','ga_crossings','ga_debug'} <= set(entries)
answer_lines = log('bypass/answers').splitlines()
answers = [line.split()[0] for line in answer_lines]
assert all(line.split()[1] in ('flip', 'down') for line in answer_lines)
entry_lines = log('bypass/entry-answers').splitlines()
assert entry_lines and all(line.split()[1] in ('flip', 'down') for line in entry_lines)
entry_functions = len(log('bypass/entries').split())
assert sorted(answers) == sorted(required)
large = log('stock.large')
assert large == log('overlay.large') and 'PANIC' not in large
assert {'decode','into','bank','plain','tag','far','long','samples','stream','encode'} <= {l.split()[0] for l in large.splitlines()}
round3 = log('stock.round3')
assert round3 == log('overlay.round3')
extra = Counter(line.split()[0] for line in round3.splitlines() if line.startswith(('ring ', 'debug ', 'filter ', 'full ', 'clear ', 'tie ', 'overflow ')))
assert all(extra[k] for k in ('ring','debug','filter','full','clear','tie','overflow'))

killed = run()
rows = list(csv.DictReader(Path('coverage.csv').open()))
root=Path(os.environ['RUST_TREE'])
# The nested web package has its own table in web/coverage.csv, kept by the
# lane that ported it; each Rust file has one row in the whole port (R6).
web=list(csv.DictReader(Path('web/coverage.csv').open()))
scope={str(p.relative_to(root)) for p in (root/'game/audio').rglob('*.rs')}
inside={x for x in scope if not x.startswith('game/audio/web/')}
assert {r['rust_path'] for r in web}==scope-inside, 'web/coverage.csv lists the web package'
assert inside=={r['rust_path'] for r in rows} and len(rows)==len(inside)
for r in rows:
    path=Path(os.environ['RUST_TREE'])/r['rust_path']
    assert path.read_bytes().count(b'\n')==int(r['rust_lines']),r['rust_path']
    assert all(Path(k).is_file() for k in r['k_paths'].split())
    assert r['kind']!='test' or r['status']=='replayed'
lines = Counter()
for row in rows:
    lines[row['kind']] += int(row['rust_lines'])
    assert row['rung']=='3'
    if row['status']=='partial':
        # An honest partial names what K does not yet do.
        assert row['kind']!='test' and 'Remaining:' in row['notes'], row['rust_path']
        continue
    assert row['status']==('replayed' if row['kind']=='test' else 'complete')
assert len(tests)==len(set(tests))
def revision(directory):
    result=subprocess.run(['git','-C',str(directory),'rev-parse','HEAD'],
                          capture_output=True,text=True)
    return result.stdout.strip() if result.returncode==0 else None

binary=Path(shutil.which(os.environ['LASER'])).resolve()
compiler=os.environ['K_PIN']
if os.environ.get('LASER_PIN',compiler)!=compiler:
    raise RuntimeError('K_PIN and LASER_PIN disagree')
reference=revision(os.environ['RUST_TREE']) or os.environ['EXACT3_PIN']
report = dict(
    compiler=compiler,compiler_sha256=digest(binary),
    rustc=log('rustc.version').strip(),rust=reference,host=platform.platform(),
    command='./check.sh',base_files=log('base.log').splitlines(),source_sha256=digest(s/'audio.lsrk'),
    coverage=dict(lines=lines, total_lines=sum(lines.values()), rung=Counter(r['rung'] for r in rows),status=Counter(r['status'] for r in rows)),
    rungs={
        '1':dict(
            commands=['laser verify audio.lsrk --lean --json',
                      'laser build audio.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libaudio.a',
                      'laser build suite.lsrk --lean --release --target=wasm32 --wasm-ld-arg -zstack-size=8388608 -o suite.wasm'],
            approved=lean['lean_approved_sites'],total=lean['lean_total_sites'],
            residual=lean['lean_total_sites']-lean['lean_approved_sites'],ok=lean['lean_certify_ok'],
            verified_fns=lean['verified_fns'],total_fns=lean['total_fns'],
            diagnostics=lean['errors'],counterexamples=lean['counterexamples']),
        '2':dict(
            commands=['cargo build --offline --locked --release -p exact-game-audio',
                      'oracle > vectors.lsrk','laser test suite.lsrk','node oracle/wasm.mjs',
                      'python3 oracle/check.py','laser test mutants.lsrk','bash oracle/harvest.sh','bash oracle/generated.sh'],
            vectors_sha256=digest(s/'vectors.lsrk'),tests=tests,
            cases_by_file={name:len(re.findall(r'^pub fn test_ga_',Path('oracle',name).read_text(),re.M))
                           for name in ['reference.lsrk','storage.lsrk','reasons.lsrk','limits.lsrk','scenes.lsrk','challenges.lsrk','audit.lsrk','schedules.lsrk','windows.lsrk','banks.lsrk']},
            arms={'Native -O3':total,'ASan/UBSan':total,'Pilot':total},
            wasm=log('wasm.log').splitlines(),mutations=killed,refused=len(killed),
            overflow_mutations=re.findall(r'FAIL test_ga_mut_(\w+): pilot=Err\("Trap\(Overflow',log('mutants.log')),
            native_only=dict(generated=generated,trace_counts=summary,traces=traces,
                probes=sum(probes.values()),probe_status=probes,probe_sha256=digest(s/'stock.probes'),
                pcm_f32_words=words,pcm_sha256=digest(s/'stock.pcm'))),
        '3':dict(
            commands=['bash oracle/adapter/run.sh','bash oracle/round3.sh','bash oracle/large.sh','bash oracle/profile.sh','bash oracle/bypass.sh',
                      'cargo test --offline --locked --no-fail-fast -p exact-game-audio -p exact-game-music',
                      'cargo run --offline --locked -p exact-game-audio --example audio_digest','example'],
            stock_passed=sum(expected),overlay_passed=sum(expected),
            audio=dict(unit=audio_unit,integration=summary['case'],doc=audio_doc,passed=sum(expected)-music),dependent='exact-game-music',
            dependent_passed=music,profiles=profiles,dispatch_checked=True,
            instrumented_abi_entries=int(log('bypass/count')),adapter_entries=len(required),
            rejected_bypasses=entries,refused_answers=answer_lines,refused_entry_answers=entry_lines,entry_functions=entry_functions,large=large.splitlines(),round3=extra,example=log('example.log').strip(),
            limitations=['Rust backs borrowed buffers and world views. The facade retains Rust const declarations.',
                         'The full Cargo cases and probes run natively. The three-arm differential uses bounded fixtures.',
                         'Rows marked partial in coverage.csv name what remains.'])})
# Cached kmutate sweeps hold only under the hashes they recorded.
report['sweeps'] = sweep_verify()
(s/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
print('Verified',total,'three-arm cases,',len(killed),'mutation refusals,',sum(expected),'integrated tests,',len(required),'bypasses and',len(answers),'answer faults refused,',len(entry_lines),'overlay functions reaching K (of',entry_functions,') refused under an entry fault,',len(large.splitlines()),'large-input lines equal')
