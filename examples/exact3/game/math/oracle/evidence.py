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


crate = Path(__file__).resolve().parents[1]
targets = {t: lean(t) for t in ['native64','wasm32']}
library = {t: lean('core-'+t) for t in targets}
legacy = json.loads(read('legacy.log'))
assert legacy['ok'] and legacy['passed']==125
replays = [json.loads(line.split(' ',1)[1]) for line in read('replay.log').splitlines()
           if line.startswith(('fixtures ', 'replay '))]
assert all(x['ok'] and x['arms']==legacy['arms'] for x in replays)
checks = sum(x['passed'] for x in replays)
assert checks == int(read('replay.count')) == 2438
names = json.loads(read('mutations.json'))
assert len(names)==len(set(names))==83
control, mutants = [json.loads(line.split(' ',1)[1]) for line in read('mutations.log').splitlines()]
assert control['passed']==mutants['failed']==len(names)
assert '2 out-of-domain overflow refusals matched' in read('differential.log')
assert 'native 103512 cases' in read('differential.log')
assert '16384 downstream sampling cases' in read('differential.log')
assert '20480 codec windows' in read('differential.log')
assert 'wasm 103512 cases' in read('wasm.log')
assert '4294967296 square roots matched' in read('exhaustive.log')
dev, release = [5,8,4,1], [5,4,4,1]
audio = [14,25,41,23,10,4,11,2]
passed('integrated.log', audio[:-1]+dev[:-1]+[audio[-1],dev[-1]]+release+[1])
receipt = {
    'crate': 'game/math',
    'exact3_pin': 'fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
    'compiler_pin': os.environ['GM_PIN'],
    'host': dict(system=platform.system(), macos=platform.mac_ver()[0], architecture=platform.machine(),
                 rustc=subprocess.check_output(['rustc','--version'], cwd=Path(os.environ['LANE_ROOT'])/'rust/game',text=True).strip()),
    'entry': 'bash check.sh',
    'math_source_sha256': hashlib.sha256(Path('math.lsrk').read_bytes()).hexdigest(),
    'rungs': {
        '1': {
            'commands': [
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
                'source oracle/prepare.sh (cargo build --offline --locked --release -p exact-game-math, ./vectors, ./cases)',
                'python3 oracle/replay.py ($LASER test each shard --target=native64 --json)',
                '$LASER test legacy.lsrk --target=native64 --json',
                'python3 oracle/mutate.py ($LASER test mutation.lsrk --target=native64 --json twice)',
                './diff', 'node oracle/wasm.mjs', 'bash oracle/exhaustive.sh',
            ],
            'rust_reference_debug': passed('reference-dev.log',dev),
            'rust_reference_release': passed('reference-release.log',release),
            'arms': legacy['arms'],
            'replay_including_fixture_checks': checks,
            'preexisting_suite_with_refusal_checks': legacy['passed'],
            'shared_fixture_checks': replays[0]['passed']-3,
            'three_arm_vectors': dict(sqrt=1000018, normalization=1001314, mix=2000000,
                                      pairs=54, small_words=88, shader_modules=3, packets=103512, words_per_packet=168),
            'native_and_wasm_packets_each': 103512,
            'native_only': dict(sqrt_words=2**32, schemas=4, codec_windows=20480, track_cases=16384, joined_shader=1, overflow_refusals=2),
            'float_comparison': 'exact words including zero sign, arithmetic NaNs by class',
            'mutation_controls': len(names), 'mutations_rejected': names,
        },
        '3': {
            'commands': [
                'bash oracle/adapter/run.sh',
                'cargo test --offline --locked -p exact-game-math -p exact-game-audio',
                'cargo test --offline --locked --release -p exact-game-math',
                'cargo test --offline --locked --release -p exact-game-math --test bits -- --ignored',
            ],
            'math_debug': sum(dev), 'math_release': sum(release), 'math_release_ignored_run_explicitly': 1,
            'audio_debug': sum(audio),
            'scope': 'Unmodified tests with K native library. Rust macro adapter limited to pinned shader invocations.',
        },
    },
}
(crate/'evidence.json').write_text(json.dumps(receipt, indent=2)+'\n')
print('Evidence written',targets)
