"""Emit a receipt only after all gates have succeeded on a single compiler pin."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess


def read(name):
    return Path(name).read_text()


def suites(name, expected):
    counts = [int(n) for n in re.findall(r'test result: ok\. (\d+) passed', read(name))]
    assert counts == expected, (name, counts)
    return counts


def three_arm(name,*paths):
    report=json.loads(read(name))
    assert report['ok'] and report['failed']==0 and report['entry_errors']==0
    assert report['test_report_version']==2
    assert [(e['path'],e['status']) for e in report['entries']]==[(p,'complete') for p in paths]
    tests=[t for entry in report['entries'] for t in entry['tests']]
    assert len(tests)==report['passed'] and all(t['status']=='passed' for t in tests)
    return report


def lean(target):
    data = json.loads(read(target+'.json'))
    assert data['ok'] and data['lean_certify_ok'] and data['verification_mode']=='lean4'
    total = data['lean_total_sites']
    approved = data['lean_approved_sites']
    assert len(data['lean_residuals']) == total-approved
    return dict(functions=data['total_fns'], approved=approved, sites=total,
                residual=total-approved, counterexamples=data['counterexamples'])


def records(name,stride):
    n, remainder=divmod(Path(name+'.bin').stat().st_size,stride)
    assert not remainder
    return n

def count(log,pattern):
    return int(re.search(pattern,read(log))[1])

targets = {t: lean(t) for t in ['native64','wasm32']}
library = {t: lean('core-'+t) for t in targets}
assembly=three_arm('assembly.json','assembly.lsrk')
assembly_wasm=json.loads(read('assembly-wasm.json'))
assert assembly['passed']==assembly_wasm['tests']==5 and assembly_wasm['short']==1
sweeps=json.loads(read('sweeps.json'))
assert all(v['inputs']['pin']==os.environ['GM_PIN'] for v in sweeps.values())
edges=count('edges.log',r'(\d+) float triples')
packets=count('edges.log',r'(\d+) packet comparisons')
shader_bytes=count('edges.log',r'(\d+) shader bytes')
assert (edges,packets,shader_bytes)==(1000,2000,3971)
guards = three_arm('guards.log','guards.lsrk')
legacy = three_arm('legacy.log','legacy.lsrk')
ties = three_arm('ties.log','ties_false.lsrk','ties_true.lsrk')
assert guards['passed']==22 and ties['passed']==2 and legacy['passed']==129
assert legacy['arms']==guards['arms']==ties['arms']
replays = [json.loads(line.split(' ',1)[1]) for line in read('replay.log').splitlines()
           if line.startswith(('fixtures ', 'replay '))]
assert all(x['ok'] and x['arms']==legacy['arms'] for x in replays)
shared_native = three_arm('shared/native.json','consumer.lsrk')
shared_wasm = json.loads(read('shared/wasm.json'))
assert shared_native['ok'] and shared_native['arms']==legacy['arms']
assert shared_native['passed']==shared_wasm['tests']==3
assert shared_wasm['packets']==records('cases',692)
assert read('shared/lerp.lsrk')==read('shared/regenerated.lsrk')
checks = sum(x['passed'] for x in replays)
assert checks == int(read('replay.count')) == 6350
mutants = json.loads(read('mutations.json'))
logs = dict((name,json.loads(body)) for name,body in (line.split(' ',1) for line in read('mutations.log').splitlines()))
control=logs.pop('control')
assert control==dict(passed=23,overflow=4,streams=5)
assert sweeps['named']['refused']==mutants and sweeps['named']['control']==control
assert logs==mutants and all('failed' in v for v in mutants.values())
assert {'M2','M4b','M9','F2','N1','N1-max','N3','N6','gm_shader_fns'} <= mutants.keys() and len(mutants)>=101
assert '4 out-of-domain overflow refusals matched' in read('differential.log')
assert 'native 1000000 scalar rows' in read('differential.log')
assert 'wasm 1000000 scalar rows' in read('wasm.log')
assert 'native 103512 cases' in read('differential.log')
assert '16384 downstream sampling cases' in read('differential.log')
assert '20480 codec windows' in read('differential.log')
assert 'wasm 103512 cases' in read('wasm.log')
assert '4294967296 square roots matched' in read('exhaustive.log')
dev, release = [5,8,4,1], [5,4,4,1]
audio = [14,25,41,23,10,4,11,2]
additional=suites('audit-reference.log',[6])[0]
integrated=suites('integrated.log', audio[:-1]+[5,additional,8,4,audio[-1],dev[-1],5,additional,4,4,1,1])
controls=json.loads(read('controls.json'))
refused=controls['refused']
assert len(set(refused))==len(refused)==controls['entries']
assert controls['x1']==['mix::exact_lerp','sin','sqrt']
assert all(name in refused for name in controls['x1'])
assert 'materialize::track' in refused and 'shader::window::typed_length' in refused
assert f"Adapter controls: {len(refused)} entries, {len(refused)} Rust answers refused" in read('integrated.log')
generated=json.loads(read('generated.log'))
rows=generated['rows_per_entry']
assert rows>=1_000_000 and sum(generated['typed_status'])==rows
assert 0<generated['invalid_utf8']<rows and 0<generated['expanded']<rows
assert len(generated['decoded_by_kind'])==4 and all(0<n<rows for n in generated['decoded_by_kind'])
receipt = {
    'crate': 'game/math',
    'exact3_pin': 'fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
    'compiler_pin': os.environ['GM_PIN'],
    'host': dict(system=platform.system(), macos=platform.mac_ver()[0], architecture=platform.machine(),
                 rustc=subprocess.check_output(['rustc','--version'], cwd=Path(os.environ['RUST_TREE'])/'game',text=True).strip()),
    'entry': 'bash check.sh',
    'math_source_sha256': hashlib.sha256(Path('math.lsrk').read_bytes()).hexdigest(),
    'rungs': {
        '1': {
            'commands': [
                'bash build.sh (core.lsrk native64 and wasm32 --lean --release)',
                '$LASER build expand.lsrk --lean --release --target=wasm32 -o expand.wasm',
                'node shaders/build.mjs',
                '$LASER verify core.lsrk --lean --target={native64,wasm32} --json',
                '$LASER verify math.lsrk --lean --target={native64,wasm32} --json',
                '$LASER build math.lsrk --target=native64 --lean --release --emit-abi native',
                'clang -O3 -std=c11 -ffp-contract=off -c native/math.c -o math.o',
                '$LASER build math.lsrk --target=wasm32 --lean --release -o math.wasm'
            ],
            'joined_library': library,
            'joined_library_with_packet_probe': targets,
        },
        '2': {
            'commands': [
                'cargo test --offline --locked -p exact-game-math',
                'cargo test --offline --locked --release -p exact-game-math',
                'source oracle/prepare.sh (cargo build --offline --locked --release -p exact-game-math, ./vectors, ./cases, ./audit)',
                'python3 oracle/replay.py ($LASER test each shard --target=native64 --json)',
                '$LASER test legacy.lsrk --target=native64 --json',
                '$LASER test guards.lsrk --target=native64 --json',
                './edges and compare the Rust shader bytes with oracle/assembly-bytes.lsrk',
                'bash oracle/assembly.sh fast and native (Wasm and three-arm fixed vectors)',
                'python3 oracle/sweeps.py (verify hashes or run kmutate and oracle/mutate.py)',
                './diff', './generated', 'bash oracle/ties.sh', 'node oracle/wasm.mjs', 'bash oracle/exhaustive.sh',
                'bash oracle/shared.sh (laser test consumer.lsrk, build --target=wasm32 --lean --release, node oracle/consumer.mjs, compare oracle/share.py)',
            ],
            'rust_reference_debug': sum(suites('reference-dev.log',dev)),
            'rust_reference_release': sum(suites('reference-release.log',release)),
            'arms': legacy['arms'],
            'replay_including_fixture_checks': checks,
            'preexisting_suite_with_refusal_checks': legacy['passed'],
            'additional_boundary_checks': guards['passed'],
            'zero_tie_configurations': ties['passed'],
            'native_generated': generated,
            'float_edges': dict(triples=edges, native_packets=packets),
            'shader_assembly': dict(bytes=shader_bytes,three_arm=assembly['passed'],wasm=assembly_wasm),
            'assembly_mutations': {k:v for k,v in sweeps['assembly'].items() if k!='inputs'},
            'sweep_record_sha256': hashlib.sha256(Path('sweeps.json').read_bytes()).hexdigest(),
            'shared_lerp': dict(sha256=hashlib.sha256(Path('shared/lerp.lsrk').read_bytes()).hexdigest(),
                                three_arm_checks=shared_native['passed'], wasm_checks=shared_wasm['tests'],
                                wasm_packets=shared_wasm['packets']),
            'shared_fixture_checks': replays[0]['passed']-4,
            'three_arm_vectors': dict(sqrt=records('roots',4), normalization=records('norm',36), mix=records('mix',4),
                                      pairs=records('pairs',16), small_words=records('small',4), shader_bytes=records('shader',1),
                                      audit_words=records('audit',4), packets=records('cases',692), words_per_packet=168,
                                      additional_scalar_rows=records('scalars',76),words_per_scalar_row=16),
            'native_and_wasm_packets_each': records('cases',692),
            'native_and_wasm_scalar_rows_each': records('scalars',76),
            'native_only': dict(sqrt_words=count('exhaustive.log',r'(\d+) square roots'),
                                schemas=count('differential.log',r'(\d+) record schemas'),
                                codec_windows=count('differential.log',r'(\d+) codec windows'),
                                track_cases=count('differential.log',r'(\d+) downstream sampling'),
                                joined_shader=1, overflow_refusals=count('differential.log',r'(\d+) out-of-domain')),
            'float_comparison': 'exact words including target-specific min/max zero signs, arithmetic NaNs by class',
            'host_bits': [line for line in read('differential.log').splitlines() if line.startswith(('nan ', 'tie '))],
            'control': control, 'mutations_rejected': len(mutants), 'first_failure': mutants,
        },
        '3': {
            'commands': [
                'bash oracle/adapter/run.sh',
                'python3 oracle/adapter/controls.py (post-call perturbations, per-entry Rust substitutions and X1)',
                'cargo test --offline --locked -p exact-game-math -p exact-game-audio',
                'cargo test --offline --locked --release -p exact-game-math',
                'cargo test --offline --locked --release -p exact-game-math --test bits -- --ignored',
            ],
            'math_debug': sum(integrated[i] for i in [7,9,10,12]),
            'math_release': sum(integrated[i] for i in [13,15,16,17]),
            'math_release_ignored_run_explicitly': integrated[18],
            'audio_debug': sum(integrated[:7])+integrated[11],
            'additional_adapter_tests_each_profile': integrated[8],
            'additional_reference_tests': additional,
            'adapter_controls': dict(entries=controls['entries'], refused=len(refused),
                                     bindings=len(controls['bindings']), x1=controls['x1'],
                                     entries_refused=refused),
            'scope': 'Unmodified tests with K native library. Rust macro adapter limited to pinned shader invocations.',
        },
    },
}
Path('evidence.json').write_text(json.dumps(receipt, indent=2)+'\n')
print('Evidence written',targets)
