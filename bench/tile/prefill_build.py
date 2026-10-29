"""Offline build against the installed decode baseline objects and packages."""
import argparse
import json
import os
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]
TILE = ROOT/'bench/tile'
BUILD = TILE/'.build'


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--fixture', action='store_true')
    args = parser.parse_args()
    os.chdir(ROOT)
    commands = []
    def run(argv):
        commands.append(list(map(str, argv)))
        subprocess.run(argv, check=True, env={**os.environ, 'CARGO_NET_OFFLINE': 'true'})
    common = ['xcrun', 'clang++', '-std=c++17', '-O3', '-ffp-contract=off', '-fobjc-arc']
    frameworks = ['-framework', 'Foundation', '-framework', 'Metal']
    run(['cargo', 'build', '-p', 'laser-tile', '--example', 'prefill_export', '--release', '--offline'])
    for name in ('reference', 'profile'):
        run(common+[TILE/f'prefill_{name}.mm', *frameworks, '-o', BUILD/f'prefill-{name}'])
    run(common+['-dynamiclib', TILE/'prefill_condition.mm', *frameworks, '-o', BUILD/'prefill-condition.dylib'])
    includes = ['-I'+str(TILE/'third_party/llama.cpp/ggml/include'),
                '-I'+str(TILE/'third_party/llama.cpp/ggml/src/ggml-metal')]
    run(common+includes+['-c', TILE/'decode_llama.mm', '-o', BUILD/'prefill-llama.o'])
    objects = sorted(p for p in (BUILD/'llama').glob('[0-9]*.o') if 'test-backend' not in p.name)
    if not objects:
        raise RuntimeError('Installed pinned GGML objects are missing; no network fallback')
    run(['xcrun', 'clang++', *objects, BUILD/'prefill-llama.o', BUILD/'metal-timestamps.dylib',
         *frameworks, '-framework', 'MetalKit', '-framework', 'Accelerate', '-o', BUILD/'prefill-llama'])
    if args.fixture:
        run([BUILD/'prefill-reference', 'fixture', BUILD/'prefill-fixture'])
    print(json.dumps(dict(kind='prefill_offline_build', commands=commands)))


if __name__ == '__main__':
    main()
