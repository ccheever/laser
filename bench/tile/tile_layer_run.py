"""Offline, counterbalanced TC6 decode epochs. Every timed epoch owns the GPU lock.
Uses decode_run's process/load/source journal and the installed baseline runners.
"""
import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time
import decode_run as base

LOCK = Path.home() / 'projects/laser-lanes/.gpu-timing.lock'


def processes():
    lines = subprocess.check_output(['ps', '-axo', 'pid,ppid,comm'], text=True).splitlines()
    names = ('decode-bench', 'decode-llama', 'decode_mlx.py', 'layer-driver-',
             'tile-attn-bench', 'metal-bench', 'laser-tile', 'tc-mpp', 'tile-mpp', 'python', 'Python')
    return [line.strip() for line in lines if any(n in line for n in names)]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--epochs', type=int, default=8)
    parser.add_argument('--start-epoch', type=int, default=0)
    parser.add_argument('--output-dir', type=Path, default=base.TILE/'results/tc-layer/paired')
    parser.add_argument('--export-dir', type=Path, default=base.TILE/'.build/tc-layer')
    args = parser.parse_args()
    results = args.output_dir.resolve()
    results.relative_to(base.TILE)
    results.mkdir(parents=True, exist_ok=True)
    os.chdir(base.ROOT)
    base.gpu_processes = processes
    export = args.export_dir.resolve()
    # Export, reference checks, compilation and validation are outside timing.
    exporter = base.ROOT/'target/release/examples/layer_export'
    fixture = base.TILE/'.build/decode-fixture'
    result = subprocess.run([exporter, fixture, export], check=True, text=True, capture_output=True)
    (results/'compiler-export.log').write_text(result.stdout+result.stderr)
    driver = next(line.split('=', 1)[1] for line in result.stdout.splitlines() if line.startswith('driver='))
    arms = [('compiler', [driver, export/'plan.json', 'benchmark']),
            ('handwritten', [base.BIN, 'layer-one', 'fused']),
            ('mlx', [base.TILE/'.venv/bin/python', base.TILE/'decode_mlx.py', '--form', 'joined']),
            ('llama', [base.TILE/'.build/decode-llama'])]
    # Balanced Latin square, then its reverse: each arm occupies each position.
    orders = [(0,1,3,2), (1,2,0,3), (2,3,1,0), (3,0,2,1)]
    for epoch in range(args.start_epoch, args.start_epoch+args.epochs):
        order = orders[epoch % 4]
        if epoch % 8 >= 4:
            order = tuple(reversed(order))
        while True:
            try:
                LOCK.mkdir()
                break
            except FileExistsError:
                print('GPU timing lock busy; retry in 15 seconds', flush=True)
                time.sleep(15)
        start = time.monotonic()
        journal = dict(epoch=epoch, order=[arms[i][0] for i in order],
                       utc_start=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                       load_before=os.getloadavg(), gpu_processes_before=processes(),
                       lock=str(LOCK), unofficial='Studio B, shared')
        try:
            for i in order:
                name, argv = arms[i]
                base.run(argv, f'{name}-{epoch}.jsonl', results=results)
                if time.monotonic()-start > 540:
                    raise RuntimeError('Epoch exceeded nine minutes; releasing timing lock')
        finally:
            journal.update(elapsed_s=time.monotonic()-start, load_after=os.getloadavg(),
                           gpu_processes_after=processes(),
                           utc_end=datetime.datetime.now(datetime.timezone.utc).isoformat())
            LOCK.rmdir()
            with (results/'epochs.jsonl').open('a') as f:
                f.write(json.dumps(journal)+'\n')
        # Recheck every compiler output and both caches after the measured runs.
        base.run([exporter, fixture, export, '--check-existing'],
                 f'agreement-{epoch}.log', results=results)
    sources = [p for p in (base.ROOT/'crates/laser-tile/src').rglob('*') if p.is_file()]
    sources += [Path(__file__), base.ROOT/'crates/laser-tile/examples/layer_export.rs']
    (results/'generated-source-hashes.json').write_text(json.dumps({p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in export.glob('*.metal')}, indent=2)+'\n')
    (results/'compiler-source-hashes.json').write_text(json.dumps({str(p.relative_to(base.ROOT)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sources}, indent=2)+'\n')


if __name__ == '__main__':
    main()
