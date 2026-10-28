"""Offline GEMV timing epochs. Every reported GPU sample is under the shared lock."""
import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time

ROOT = Path(__file__).resolve().parents[2]
TILE = ROOT / 'bench/tile'
RESULTS = TILE / 'results/tile-gemv'
CANDIDATES = TILE / '.build/gemv-candidates'
LOCK = Path.home() / 'projects/laser-lanes/.gpu-timing.lock'


def processes():
    output = subprocess.check_output(['ps', '-axo', 'pid,ppid,comm'], text=True)
    names = ('metal-bench', 'decode-bench', 'llama-bench', 'gemv-bench', 'tile-driver',
             'laser-tile-driver', 'test-backend-ops', 'Python', 'python', 'attn', 'mpp')
    return [line.strip() for line in output.splitlines() if any(n in line for n in names)]


def hashes():
    files = list((ROOT / 'crates/laser-tile/src').glob('*.rs'))
    files += list(CANDIDATES.glob('*.metal'))
    files += [TILE / n for n in ('gemv_bench.mm', 'gemv_run.py', 'decode_kernels.metal',
                                'decode_common.h', 'decode_reference.h', 'mlx_bench.py', 'metal_timestamps.mm')]
    return {str(p.relative_to(ROOT)): hashlib.sha256(p.read_bytes()).hexdigest() for p in files}


def run(argv, name, deadline):
    argv = [str(a) for a in argv]
    record = dict(argv=argv, cwd=str(ROOT), utc_start=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                  load_before=os.getloadavg(), gpu_processes_before=processes(), lock=str(LOCK),
                  unofficial='Studio B, shared', stdout=name + '.jsonl', stderr=name + '.stderr', source_hashes=hashes())
    start = time.monotonic()
    with (RESULTS / (name + '.jsonl')).open('w') as out, (RESULTS / (name + '.stderr')).open('w') as err:
        child = subprocess.Popen(argv, cwd=ROOT, stdout=out, stderr=err)
        record['pid'] = child.pid
        try:
            code = child.wait(timeout=max(1, deadline - time.monotonic()))
        except subprocess.TimeoutExpired:
            child.kill()
            child.wait()
            raise RuntimeError('Timing epoch exceeded 9-minute limit')
    record.update(exit_code=code, elapsed_s=time.monotonic() - start, load_after=os.getloadavg(),
                  gpu_processes_after=processes(), utc_end=datetime.datetime.now(datetime.timezone.utc).isoformat())
    with (RESULTS / 'commands.jsonl').open('a') as out:
        out.write(json.dumps(record) + '\n')
    print(name, 'exit', code, 'elapsed', round(record['elapsed_s'], 2), flush=True)
    if code:
        raise RuntimeError('Failed ' + name + ': ' + (RESULTS / (name + '.stderr')).read_text())


def epoch(commands):
    while True:
        try:
            LOCK.mkdir()
            break
        except FileExistsError:
            print('Waiting for GPU timing lock (15 seconds)', flush=True)
            time.sleep(15)
    start = time.monotonic()
    print('Acquired GPU timing lock', flush=True)
    try:
        for argv, name in commands:
            run(argv, name, start + 540)
    finally:
        LOCK.rmdir()
        print('Released GPU timing lock after', round(time.monotonic() - start, 2), 'seconds', flush=True)


def select(label):
    rows = [json.loads(line) for line in (RESULTS / (label + '.jsonl')).read_text().splitlines()]
    best = {}
    for r in rows:
        if r['kind'] != 'tile_gemv':
            continue
        key = (r['M'], r['K'])
        if key not in best or r['median_us'] < best[key]['median_us']:
            best[key] = r
    with (CANDIDATES / 'selected.txt').open('w') as out:
        for r in best.values():
            out.write(f"{r['M']} {r['K']} {r['threads']} {r['rows_per_simd']} {r['unroll']} {r['source']}\n")
    (RESULTS / 'selected.json').write_text(json.dumps(list(best.values()), indent=2) + '\n')


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('mode', choices=['sweep', 'confirm'])
    parser.add_argument('--label', default='sweep')
    parser.add_argument('--epochs', type=int, default=3)
    parser.add_argument('--start-epoch', type=int, default=0)
    args = parser.parse_args()
    RESULTS.mkdir(parents=True, exist_ok=True)
    os.chdir(ROOT)
    if args.mode == 'sweep':
        epoch([([TILE / '.build/gemv-bench', CANDIDATES, CANDIDATES / 'manifest.txt'], args.label)])
        select(args.label)
    else:
        for i in range(args.start_epoch, args.start_epoch + args.epochs):
            command = [TILE / '.build/gemv-bench', CANDIDATES, CANDIDATES / 'selected.txt']
            if i % 2:
                command.append('reverse')
            commands = [(command, f'confirm-{i}'),
                        ([TILE / '.venv/bin/python', TILE / 'mlx_bench.py'], f'mlx-{i}')]
            if i % 2:
                commands.reverse()
            epoch(commands)


if __name__ == '__main__':
    main()
