"""Offline TC4 attention validation/timing, serialized by the shared GPU lock."""
import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time

ROOT = Path(__file__).resolve().parents[2]
EXPORT = ROOT / 'bench/tile/.build/tc-attn'
BINARY = ROOT / 'bench/tile/.build/tile-attn-bench'
LOCK = Path.home() / 'projects/laser-lanes/.gpu-timing.lock'


def gpu_processes():
    names = ('metal', 'decode', 'tile-attn', 'driver-', 'llama', 'mlx', 'gemv', 'mpp')
    lines = subprocess.check_output(['ps', '-axo', 'pid,ppid,comm'], text=True).splitlines()
    return [line.strip() for line in lines if any(name in line.lower() for name in names)]


def hashes():
    paths = list((ROOT / 'crates/laser-tile/src').glob('attention*'))
    paths += list(EXPORT.glob('*.metal'))
    paths += [ROOT / 'bench/tile'/name for name in ('tile_attn_bench.mm', 'tile_attn_run.py', 'decode_kernels.metal', 'decode_reference.h', 'decode_common.h')]
    return {str(p.relative_to(ROOT)): hashlib.sha256(p.read_bytes()).hexdigest() for p in paths}


def run(argv, name, results, locked=False):
    record = dict(argv=[str(a) for a in argv], utc_start=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                  load_before=os.getloadavg(), gpu_processes_before=gpu_processes(),
                  timing_lock_held=locked, unofficial='Studio B, shared', source_hashes=hashes())
    start = time.monotonic()
    with (results/name).open('w') as stdout, (results/(name+'.stderr')).open('w') as stderr:
        child = subprocess.Popen(argv, cwd=ROOT, stdout=stdout, stderr=stderr)
        record['pid'] = child.pid
        try:
            code = child.wait(timeout=240)
        except subprocess.TimeoutExpired:
            child.kill()
            code = child.wait()
    record.update(exit_code=code, elapsed_s=time.monotonic()-start, load_after=os.getloadavg(),
                  gpu_processes_after=gpu_processes(), utc_end=datetime.datetime.now(datetime.timezone.utc).isoformat())
    with (results/'commands.jsonl').open('a') as journal:
        journal.write(json.dumps(record)+'\n')
    print(name, 'exit', code, 'seconds', round(record['elapsed_s'], 3), flush=True)
    if code:
        raise RuntimeError('failed: '+name)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--output-dir', default='bench/tile/results/tc-attn')
    parser.add_argument('--build', action='store_true')
    parser.add_argument('--validate', action='store_true')
    parser.add_argument('--time', action='store_true')
    parser.add_argument('--epochs', type=int, default=5)
    args = parser.parse_args()
    results = ROOT / args.output_dir
    results.mkdir(parents=True, exist_ok=True)
    if args.build:
        run(['cargo', 'run', '-p', 'laser-tile', '--example', 'attention_export', '--', str(EXPORT), '8', '256'], 'export.log', results)
        run(['xcrun', 'clang++', '-std=c++17', '-O3', '-ffp-contract=off', '-fobjc-arc',
             'bench/tile/tile_attn_bench.mm', '-framework', 'Foundation', '-framework', 'Metal', '-o', str(BINARY)], 'build.log', results)
    if args.validate:
        run([str(BINARY), str(EXPORT), 'validate'], 'reference-validation.jsonl', results)
    if args.time:
        for epoch in range(args.epochs):
            while True:
                try:
                    LOCK.mkdir()
                    break
                except FileExistsError:
                    print('waiting for GPU timing lock; retry in 15 seconds', flush=True)
                    time.sleep(15)
            try:
                order = ['generated', 'handwritten'] if epoch % 2 == 0 else ['handwritten', 'generated']
                for arm in order:
                    run([str(BINARY), str(EXPORT), arm], f'{arm}-{epoch}.jsonl', results, locked=True)
            finally:
                LOCK.rmdir()


if __name__ == '__main__':
    main()
