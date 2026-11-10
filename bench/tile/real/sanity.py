"""Repeat selected synthetic decode/prefill arms without changing their arithmetic."""
import argparse
import json
import os
from pathlib import Path
from protocol import HERE, ROOT, STAGE, TILE, run, locked


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('mode', choices=['decode', 'prefill'])
    parser.add_argument('--epochs', type=int, default=8)
    args = parser.parse_args()
    results = HERE / 'results' / ('sanity-'+args.mode)
    results.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ, CARGO_TARGET_DIR=str(STAGE/'target'))
    fixture = TILE/'.build'/('decode-fixture' if args.mode == 'decode' else 'prefill-fixture')
    export = TILE/'.build'/('sanity-'+args.mode)
    exporter = STAGE/'target/release/examples'/('layer_export' if args.mode == 'decode' else 'prefill_export')
    argv = [exporter, fixture, export]
    if args.mode == 'prefill':
        argv += ['--unfused', '--flash', '--bm', '64', '--bn', '32', '--bk', '64']
        env.update(LASER_TILE_CONDITIONER=str(TILE/'.build/prefill-condition.dylib'),
                   LASER_TILE_CONDITION_SOURCE=str(TILE/'kernels.metal'))
    run(argv, results/'export.log', env=env)
    driver = next(line.split('=', 1)[1] for line in (results/'export.log').read_text().splitlines()
                  if line.startswith('driver='))
    arms = [('tile', [driver, export/'plan.json', 'benchmark']),
            ('mlx', [TILE/'.venv/bin/python', TILE/'decode_mlx.py', *(['--form','joined'] if args.mode=='decode' else ['--prefill'])]),
            ('llama', [TILE/'.build'/('decode-llama' if args.mode=='decode' else 'prefill-llama'), *([] if args.mode=='decode' else ['--prefill'])])]
    for epoch in range(args.epochs):
        order = arms[epoch%3:]+arms[:epoch%3]
        if epoch%6>=3:
            order.reverse()
        with locked(results/f'epoch-{epoch}.json') as start:
            import time
            for name, command in order:
                run(command, results/f'{name}-{epoch}.jsonl', env=env,
                    timeout=max(1,540-(time.monotonic()-start)))
        if args.mode == 'decode':
            run([exporter,fixture,export,'--check-existing'],results/f'agreement-{epoch}.log',env=env)
        else:
            run([TILE/'.build/prefill-reference','verify',export,'64','--flash'],
                results/f'agreement-{epoch}.jsonl',env=env)


if __name__ == '__main__':
    main()
