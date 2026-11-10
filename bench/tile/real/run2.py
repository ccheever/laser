"""Sixteen exactly position-balanced epochs in each memory regime, unofficial."""
import argparse
import json
import os
import time
from paths2 import B1, EXPORTS, FIXTURES, HERE, PYTHON, RESULTS, STAGE, locked, run


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--epochs', type=int, default=16)
    parser.add_argument('--start-epoch', type=int, default=0)
    args = parser.parse_args()
    env = dict(os.environ, CARGO_TARGET_DIR=str(STAGE/'target'))
    for epoch in range(args.start_epoch, args.epochs):
        regimes = ['repeated', 'rotating']
        if epoch % 2:
            regimes.reverse()
        for regime in regimes:
            directory = RESULTS/'timing'/regime
            directory.mkdir(parents=True, exist_ok=True)
            arms = dict(tile=[B1/'rotate-tile', B1/(regime+'-plans.json'), 'benchmark'],
                        mlx=[PYTHON, HERE/'rotate_mlx2.py', regime],
                        llama=[B1/'rotate-llama', FIXTURES, regime])
            # Three cyclic blocks put every arm once in every position within
            # each epoch. Reversing alternate epochs balances all six orders.
            names = ['tile', 'mlx', 'llama']
            if epoch % 2:
                names.reverse()
            orders = [names[i:]+names[:i] for i in range(3)]
            (directory/f'orders-{epoch}.json').write_text(json.dumps(orders)+'\n')
            with locked(directory/f'epoch-{epoch}.json') as start:
                for block, order in enumerate(orders):
                    for name in order:
                        output = directory/f'{name}-{epoch}-{block}.jsonl'
                        if output.exists():
                            raise RuntimeError('Refuse to overwrite a timing run: '+str(output))
                        run(arms[name], output, env=env,
                            timeout=max(1, 540-(time.monotonic()-start)))
            run([STAGE/'target/release/examples/layer_export', FIXTURES/'2', EXPORTS/'2',
                 '--check-existing'], directory/f'envelope-{epoch}.log', env=env, check=False)


if __name__ == '__main__':
    main()
