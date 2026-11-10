"""Real layer decode through the unchanged tile plan and pinned baseline arms."""
import argparse
import os
import time
from protocol import HERE, STAGE, TILE, run, locked


def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--epochs',type=int,default=8)
    args=parser.parse_args()
    results=HERE/'results/real-decode'
    results.mkdir(parents=True,exist_ok=True)
    fixture=TILE/'.build/real-fixture'
    export=TILE/'.build/real-layer'
    exporter=STAGE/'target/release/examples/layer_export'
    env=dict(os.environ,CARGO_TARGET_DIR=str(STAGE/'target'))
    run([TILE/'.build/real-reference',fixture],results/'reference.log',env=env)
    run([exporter,fixture,export],results/'export.log',env=env)
    driver=next(s.split('=',1)[1] for s in (results/'export.log').read_text().splitlines() if s.startswith('driver='))
    arms=[('tile',[driver,export/'plan.json','benchmark']),
          ('mlx',[TILE/'.venv/bin/python',HERE/'real_mlx.py']),
          ('llama',[TILE/'.build/real-llama',fixture])]
    for epoch in range(args.epochs):
        order=arms[epoch%3:]+arms[:epoch%3]
        if epoch%6>=3:order.reverse()
        with locked(results/f'epoch-{epoch}.json') as start:
            for name,argv in order:
                # Retain failure and timing evidence; never relax failed checks.
                run(argv,results/f'{name}-{epoch}.jsonl',env=env,
                    timeout=max(1,540-(time.monotonic()-start)),check=False)
        run([exporter,fixture,export,'--check-existing'],results/f'agreement-{epoch}.log',env=env,check=False)


if __name__=='__main__':main()
