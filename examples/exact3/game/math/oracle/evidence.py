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


def passed(name, expected):
    counts = [int(n) for n in re.findall(r'test result: ok\. (\d+) passed', read(name))]
    assert counts == expected, (name, counts)
    return sum(counts)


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
guards = json.loads(read('guards.log'))
assert guards['ok'] and guards['failed']==0 and guards['passed']==18
legacy = json.loads(read('legacy.log'))
assert legacy['ok'] and legacy['passed']==129 and legacy['arms']==guards['arms']
replays = [json.loads(line.split(' ',1)[1]) for line in read('replay.log').splitlines()
           if line.startswith(('fixtures ', 'replay '))]
assert all(x['ok'] and x['arms']==legacy['arms'] for x in replays)
shared_native = json.loads(read('shared/native.json'))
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
passed('integrated.log', audio[:-1]+[5,3,8,4,audio[-1],dev[-1],5,3,4,4,1,1])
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
                'python3 oracle/mutate.py (build each edit --target=wasm32 --lean --release, node oracle/replay-wasm.mjs, three-arm fixtures for invalidated certificates)',
                './diff', 'node oracle/wasm.mjs', 'bash oracle/exhaustive.sh',
                'bash oracle/shared.sh (laser test consumer.lsrk, build --target=wasm32 --lean --release, node oracle/consumer.mjs, compare oracle/share.py)',
            ],
            'rust_reference_debug': passed('reference-dev.log',dev),
            'rust_reference_release': passed('reference-release.log',release),
            'arms': legacy['arms'],
            'replay_including_fixture_checks': checks,
            'preexisting_suite_with_refusal_checks': legacy['passed'],
            'additional_boundary_checks': guards['passed'],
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
            'float_comparison': 'exact words except arithmetic NaNs by class and either zero in Rust min/max ties',
            'host_bits': [line for line in read('differential.log').splitlines() if line.startswith(('nan ', 'tie '))],
            'control': control, 'mutations_rejected': len(mutants), 'first_failure': mutants,
        },
        '3': {
            'commands': [
                'bash oracle/adapter/run.sh',
                'cargo test --offline --locked -p exact-game-math -p exact-game-audio',
                'cargo test --offline --locked --release -p exact-game-math',
                'cargo test --offline --locked --release -p exact-game-math --test bits -- --ignored',
            ],
            'math_debug': sum(dev), 'math_release': sum(release), 'math_release_ignored_run_explicitly': 1,
            'audio_debug': sum(audio), 'additional_adapter_tests_each_profile': 3,
            'scope': 'Unmodified tests with K native library. Rust macro adapter limited to pinned shader invocations.',
        },
    },
}
Path('evidence.json').write_text(json.dumps(receipt, indent=2)+'\n')
print('Evidence written',targets)
