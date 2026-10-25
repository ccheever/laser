#!/usr/bin/env python3
"""Build, differential-check and unofficially time isolated S4 prototypes.

Requires local dev inputs and already-built baseline arms. Never discovers or
opens held-out inputs. No command here writes a proof receipt or default image.
@ref LLP 0002.003#115-for-ccheever — benchmark and differential-test before proof.
"""
import argparse
import hashlib
import json
import os
import pathlib
import subprocess

import image

HERE, ROOT, RAW = image.HERE, image.ROOT, image.RAW
MODES = ['baseline', 'nozero', 'widehomes', 'nozero-wide', 'leaf-calls', 'calls',
         'cache', 'branches', 'combined', 'fragment', 'ranges', 'promote',
         'promote-cache', 'postopt', 's1', 'combined-s1', 'postopt-s1']
ENV = {**os.environ, 'RUSTFLAGS': '-C target-cpu=native', 'LEAN_NUM_THREADS': '1'}


def command(args, name, cwd=ROOT, env=ENV):
    with (RAW / f'{name}.log').open('w') as log:
        result = subprocess.run([str(a) for a in args], cwd=cwd, env=env, stdout=log, stderr=subprocess.STDOUT)
    if result.returncode:
        print((RAW / f'{name}.log').read_text()[-10000:])
        raise SystemExit(f'{name}: exit {result.returncode}')
    print(f'{name}: PASS', flush=True)


def build():
    (RAW / 'bins').mkdir(exist_ok=True)
    for mode in MODES:
        if mode in ('fragment', 'ranges'):
            command(['lake', 'env', 'lean', '--run', '../showcase/lexer/arm-d/experiments/FragmentRewrite.lean', mode],
                    f'generate-{mode}', ROOT / 'validator')
        else:
            script = 'image.py' if mode in ('baseline', 'nozero', 'widehomes', 'nozero-wide') else \
                'promote.py' if mode.startswith('promote') else \
                'postopt.py' if mode == 'postopt' else \
                'splice.py' if mode.endswith('s1') else 'optimize.py'
            command(['python3', HERE / script, *([] if mode == 'postopt' else [mode])], f'generate-{mode}')
        command(['cargo', 'build', '--release', '--manifest-path', HERE / 'Cargo.toml'],
                f'build-{mode}', env={**ENV, 'EXPERIMENT_ASM': str(RAW / f'{mode}.s')})
        binary = RAW / 'bins' / mode
        binary.write_bytes((HERE / 'target/release/arm-d-experiment').read_bytes())
        binary.chmod(0o755)
    hashes = {mode: hashlib.sha256((RAW / 'bins' / mode).read_bytes()).hexdigest() for mode in MODES}
    (RAW / 'executable-hashes.json').write_text(json.dumps(hashes, indent=2)+'\n')


def verify():
    binaries = [RAW / 'bins/arm-b'] + [RAW / 'bins' / mode for mode in MODES]
    command(['node', ROOT / 'showcase/lexer/bench/same-spans.mjs', *binaries], 'equality-final-dev')
    command(['node', ROOT / 'showcase/lexer/bench/same-spans.mjs', *binaries,
             '--input', ROOT / 'showcase/lexer/bench/raw/dev-accepted.cat'], 'equality-final-cat')
    for mode in MODES:
        command([RAW / 'bins' / mode, '--goldens', ROOT / 'ladder/02-lexer/fixtures'], f'goldens-{mode}')


def bench(iters, rounds):
    binaries = [RAW / 'bins' / mode for mode in ['arm-b', 'arm-c', 'arm-d-proved', *MODES]]
    command(['node', ROOT / 'showcase/lexer/bench/run.mjs', *binaries,
             '--input', ROOT / 'showcase/lexer/bench/raw/dev-accepted.cat', '--rounds', rounds,
             '--iters', iters, '--warmup', '5', '--unofficial', '--out', RAW / 'final-timing.jsonl'], 'timing-final')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=['build', 'verify', 'bench'])
    parser.add_argument('--iters', default='50')
    parser.add_argument('--rounds', default='9')
    args = parser.parse_args()
    RAW.mkdir(exist_ok=True)
    if args.action == 'build':
        build()
    elif args.action == 'verify':
        verify()
    else:
        bench(args.iters, args.rounds)
