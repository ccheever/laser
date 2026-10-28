"""Offline TC6 prefill epochs: checked exports, GPU lock, matched SG conditioning."""
import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time
import decode_run as base
from tile_layer_run import LOCK


def processes():
    rows = subprocess.check_output(['ps', '-axo', 'pid,ppid,%cpu,comm'], text=True).splitlines()
    names = ('prefill', 'tune', 'decode', 'layer-driver', 'mlx', 'metal', 'ggml', 'Python', 'python', 'laser-tile')
    return [r.strip() for r in rows if any(n in r for n in names)]


def run(argv, path, timeout=480, env=None):
    before = dict(argv=list(map(str, argv)), utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                  load=os.getloadavg(), gpu_processes=processes())
    start = time.monotonic()
    with path.open('w') as out, Path(str(path)+'.stderr').open('w') as err:
        r = subprocess.run(argv, stdout=out, stderr=err, timeout=timeout, env=env)
    before.update(elapsed_s=time.monotonic()-start, status=r.returncode,
                  load_after=os.getloadavg(), gpu_processes_after=processes())
    Path(str(path)+'.command.json').write_text(json.dumps(before, indent=2)+'\n')
    if r.returncode:
        raise RuntimeError(f'{argv[0]} exited {r.returncode}; see {path}.stderr')


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--epochs', type=int, default=8)
    parser.add_argument('--start', type=int, default=0)
    parser.add_argument('--output', type=Path, default=base.TILE/'results/tc-prefill/paired')
    parser.add_argument('--arms', default='fused,unfused,mlx,llama')
    parser.add_argument('--flash', action='store_true')
    parser.add_argument('--fused-tile', help='optional BM,BN,BK override for the fused control')
    parser.add_argument('--checked-schedule', type=Path)
    parser.add_argument('--no-condition', action='store_true')
    parser.add_argument('--bm', type=int, default=64)
    parser.add_argument('--bn', type=int, default=32)
    parser.add_argument('--bk', type=int, default=64)
    args = parser.parse_args()
    os.chdir(base.ROOT)
    results = args.output.resolve()
    results.mkdir(parents=True, exist_ok=True)
    names = args.arms.split(',')
    exporter = base.ROOT/'target/release/examples/prefill_export'
    fixture = base.TILE/'.build/prefill-fixture'
    arms = {}
    for name in names:
        if name not in ('fused', 'unfused'):
            continue
        export = base.TILE/('.build/prefill-'+name)
        argv = [exporter, fixture, export, '--bm', str(args.bm), '--bn', str(args.bn), '--bk', str(args.bk)]
        if args.flash:
            argv += ['--flash']
        else:
            argv += ['--simple-attention']
        if name == 'fused':
            argv += ['--fused']
            if args.fused_tile:
                fbm, fbn, fbk = args.fused_tile.split(',')
                argv[argv.index('--bm')+1] = fbm
                argv[argv.index('--bn')+1] = fbn
                argv[argv.index('--bk')+1] = fbk
        if args.checked_schedule:
            argv += ['--checked-schedule', str(args.checked_schedule)]
        if name == 'unfused':
            argv += ['--unfused']
        path = results/(name+'-export.log')
        run(argv, path)
        driver = next(line.split('=', 1)[1] for line in path.read_text().splitlines() if line.startswith('driver='))
        arms[name] = [driver, export/'plan.json', 'benchmark']
    arms.update(mlx=[base.TILE/'.venv/bin/python', base.TILE/'decode_mlx.py', '--prefill'],
                llama=[base.TILE/'.build/prefill-llama', '--prefill'])
    env = os.environ.copy()
    if not args.no_condition:
        env['LASER_TILE_CONDITIONER'] = str(base.TILE/'.build/prefill-condition.dylib')
        env['LASER_TILE_CONDITION_SOURCE'] = str(base.TILE/'kernels.metal')
    orders = [(0, 1, 3, 2), (1, 2, 0, 3), (2, 3, 1, 0), (3, 0, 2, 1)]
    for epoch in range(args.start, args.start+args.epochs):
        order = [names[i] for i in orders[epoch % 4]] if len(names)==4 else names[epoch % len(names):]+names[:epoch % len(names)]
        if epoch % 8 >= 4:
            order.reverse()
        while True:
            try:
                LOCK.mkdir()
                break
            except FileExistsError:
                print('GPU timing lock busy; retry in 15 seconds', flush=True)
                time.sleep(15)
        start = time.monotonic()
        journal = dict(epoch=epoch, order=order, utc_start=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                       load_before=os.getloadavg(), gpu_processes_before=processes(), lock=str(LOCK),
                       unofficial='Studio B, shared', conditioning=not args.no_condition)
        try:
            for name in order:
                left = 540-(time.monotonic()-start)
                if left < 1:
                    raise RuntimeError('Nine minute epoch limit reached')
                print(f'epoch {epoch}: {name}', flush=True)
                run(arms[name], results/f'{name}-{epoch}.jsonl', timeout=left, env=env)
        finally:
            journal.update(elapsed_s=time.monotonic()-start, load_after=os.getloadavg(),
                           gpu_processes_after=processes(), utc_end=datetime.datetime.now(datetime.timezone.utc).isoformat())
            LOCK.rmdir()
            with (results/'epochs.jsonl').open('a') as f:
                f.write(json.dumps(journal)+'\n')
        for name in names:
            if name in ('fused', 'unfused'):
                run([base.TILE/'.build/prefill-reference', 'verify', base.TILE/('.build/prefill-'+name), (args.fused_tile.split(',')[2] if name=='fused' and args.fused_tile else str(args.bk))]+(['--flash'] if args.flash else []),
                    results/f'{name}-agreement-{epoch}.jsonl')
    sources = list((base.ROOT/'crates/laser-tile/src').glob('*'))+list(base.TILE.glob('prefill*'))
    (results/'source-sha256.json').write_text(json.dumps({str(p.relative_to(base.ROOT)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sources if p.is_file()}, indent=2)+'\n')


if __name__ == '__main__':
    main()
