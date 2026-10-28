"""Serial TC-decode epochs and an argv/load/status journal. No network operations."""
import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import resource
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[2]
TILE = ROOT / 'bench/tile'
RESULTS = TILE / 'results/decode'
BIN = 'bench/tile/.build/decode-bench'
SOURCES = ('decode_bench.mm', 'decode_common.h', 'decode_reference.h', 'decode_kernels.metal',
           'decode_llama.mm', 'decode_mlx.py', 'decode_run.py', 'decode_summarize.py',
           'metal_timestamps.mm', 'mlx_bench.py', 'llama_bench.mm', 'build_llama.py')


def source_hashes():
    return {p: hashlib.sha256((TILE/p).read_bytes()).hexdigest() for p in SOURCES}


def gpu_processes():
    text = subprocess.check_output(['ps', '-axo', 'pid,ppid,comm'], text=True)
    names = ('metal-bench', 'decode-bench', 'llama-bench', 'tile-driver', 'laser-tile-driver', 'test-backend-ops')
    return [line.strip() for line in text.splitlines() if any(name in line for name in names)]


def run(argv, name, expected=0, results=RESULTS):
    argv = [str(a) for a in argv]
    record = dict(argv=argv, cwd=str(ROOT), utc_start=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                  load_before=os.getloadavg(), gpu_processes_before=gpu_processes(),
                  stdout=str((results/name).relative_to(TILE)),
                  stderr=str((results/(name+'.stderr')).relative_to(TILE)),
                  source_hashes=source_hashes())
    start = time.monotonic()
    with (results/name).open('w') as out, (results/(name+'.stderr')).open('w') as err:
        child = subprocess.Popen(argv, cwd=ROOT, stdout=out, stderr=err)
        record['pid'] = child.pid
        code = child.wait()
    record.update(exit_code=code, elapsed_s=time.monotonic()-start, load_after=os.getloadavg(),
                  gpu_processes_after=gpu_processes(), utc_end=datetime.datetime.now(datetime.timezone.utc).isoformat())
    with (results/'commands.jsonl').open('a') as out:
        out.write(json.dumps(record)+'\n')
    print(name, 'exit', code, 'elapsed', round(record['elapsed_s'], 2), flush=True)
    if code != expected:
        raise RuntimeError('Unexpected exit: '+name)


def build(results):
    run(['xcrun', 'clang++', '-std=c++17', '-O3', '-ffp-contract=off', '-fobjc-arc',
         'bench/tile/decode_bench.mm', '-framework', 'Foundation', '-framework', 'Metal', '-o', BIN], 'build.log', results=results)
    run(['xcrun', 'clang++', '-std=c++17', '-O2', '-fobjc-arc', '-dynamiclib',
         'bench/tile/metal_timestamps.mm', '-framework', 'Foundation', '-framework', 'Metal',
         '-o', 'bench/tile/.build/metal-timestamps.dylib'], 'build-timestamps.log', results=results)
    run([BIN, 'fixture'], 'fixture.jsonl', results=results)


def build_llama(results):
    objects = TILE/'.build/llama'
    if not (objects/'0-ggml.o').exists():
        journal = TILE/'results/llama-build-commands.json'
        previous = journal.read_bytes() if journal.exists() else None
        try:
            run([sys.executable, 'bench/tile/build_llama.py'], 'build-llama-dependencies.log', results=results)
            (results/'build-llama-dependencies-argv.json').write_bytes(journal.read_bytes())
        finally:
            if previous is not None:
                journal.write_bytes(previous)
    argv = ['xcrun', 'clang++', '-std=c++17', '-O3', '-ffp-contract=off', '-fobjc-arc',
            '-I'+str(TILE/'third_party/llama.cpp/ggml/include'), 'bench/tile/decode_llama.mm']
    argv += [str(next(objects.glob(str(i)+'-*.o'))) for i in range(30)]
    argv += ['bench/tile/.build/metal-timestamps.dylib', '-framework', 'Foundation', '-framework',
             'Metal', '-framework', 'MetalKit', '-framework', 'Accelerate', '-o',
             'bench/tile/.build/decode-llama']
    run(argv, 'build-decode-llama.log', results=results)
    for name in ('ggml-common.h', 'ggml-metal.metal', 'ggml-metal-impl.h'):
        (TILE/'.build'/name).write_bytes((objects/name).read_bytes())


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--build', action='store_true')
    parser.add_argument('--sweep', action='store_true')
    parser.add_argument('--build-llama', action='store_true')
    parser.add_argument('--validate', action='store_true')
    parser.add_argument('--tune', action='store_true')
    parser.add_argument('--profile', action='store_true')
    parser.add_argument('--paired-layers', action='store_true',
                        help='One form per process, alternate arm order each epoch to expose timing drift')
    parser.add_argument('--output-dir', type=Path, default=RESULTS,
                        help='Results directory inside bench/tile; use a fresh path to preserve prior runs')
    parser.add_argument('--layer-schedule', nargs=4, type=int, default=[512, 512, 8, 256],
                        metavar=('QKV_THREADS', 'GATE_THREADS', 'SPLITS', 'ATTENTION_THREADS'))
    parser.add_argument('--epochs', type=int, default=0)
    parser.add_argument('--start-epoch', type=int, default=0)
    parser.add_argument('--mode', choices=('all', 'overhead', 'gemv', 'layer', 'mlx', 'llama',
                                          'bar-mlx', 'bar-llama'), default='all')
    args = parser.parse_args()
    os.chdir(ROOT)
    results = args.output_dir.resolve()
    results.relative_to(TILE)
    results.mkdir(parents=True, exist_ok=True)
    (TILE/'.build').mkdir(exist_ok=True)
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
    if args.build:
        build(results)
    if args.build_llama:
        build_llama(results)
    if args.validate:
        run([BIN, 'validate'], 'validation.jsonl', results=results)
    if args.sweep:
        for mode in ('gemv', 'layer'):
            run([BIN, mode], 'sweep-'+mode+'.jsonl', results=results)
    for enabled, mode in ((args.tune, 'layer-tune'), (args.profile, 'layer-profile')):
        if enabled:
            run([BIN, mode], mode+'.jsonl', results=results)
    for epoch in range(args.start_epoch, args.start_epoch+args.epochs):
        if args.paired_layers:
            arms = [('unfused', [BIN, 'layer-one', 'unfused']),
                    ('fused', [BIN, 'layer-one', 'fused']),
                    ('mlx', [TILE/'.venv/bin/python', 'bench/tile/decode_mlx.py', '--form', 'joined']),
                    ('llama', ['bench/tile/.build/decode-llama'])]
            if epoch % 2:
                arms.reverse()
            for name, argv in arms:
                run(argv, 'paired-'+name+'-'+str(epoch)+'.jsonl', results=results)
            continue
        # Every process completes before the next starts. Short jobs in tc-emit may
        # still appear between process snapshots; these are shared-machine results.
        for mode in ('overhead', 'gemv-final', 'bar-mlx', 'bar-llama', 'layer-final', 'mlx', 'llama'):
            if args.mode != 'all' and args.mode != mode.replace('-final', ''):
                continue
            if mode == 'bar-mlx':
                run([TILE/'.venv/bin/python', 'bench/tile/mlx_bench.py'], 'bar-mlx-'+str(epoch)+'.jsonl', results=results)
            elif mode == 'bar-llama':
                run(['bench/tile/.build/llama/llama-bench', 'f32'], 'bar-llama-'+str(epoch)+'.jsonl', results=results)
            elif mode == 'mlx':
                run([TILE/'.venv/bin/python', 'bench/tile/decode_mlx.py'], 'mlx-'+str(epoch)+'.jsonl', results=results)
            elif mode == 'llama':
                run(['bench/tile/.build/decode-llama'], 'llama-'+str(epoch)+'.jsonl', results=results)
            else:
                argv = [BIN, mode]
                if mode == 'layer-final':
                    argv += args.layer_schedule
                run(argv, mode+'-'+str(epoch)+'.jsonl', results=results)
    (results/'source-hashes.json').write_text(json.dumps(source_hashes(), indent=2)+'\n')


if __name__ == '__main__':
    main()
