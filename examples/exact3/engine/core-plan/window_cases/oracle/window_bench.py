"""Measure the original compact calls against the lead's native K owner."""
import json
import os
import shutil
import platform
import statistics
import subprocess
import time
import zlib

import adapter


def bench(work, group, laser, run, identity):
    adapter.index(work, run, laser)
    abi = work/'abi'
    cases = json.loads(zlib.decompress((group/'oracle/compact.z').read_bytes()))
    bands = [(a, r) for _, a, r in cases if a[7:10] == [0x4064000000000000, 0, 0]]
    args = bands[0][0]
    assert len(bands) == 72 and all(a[10:] == args[10:] for a, _ in bands)
    measurements, queries = [], []
    start = 0
    for i in range(12, len(args), 3):
        stop, bits, measured = args[i:i+3]
        if measured:
            measurements.extend((row, bits) for row in range(start, stop))
        start = stop
    for a, r in bands:
        queries.append(f'({a[6]}u64,{r[3]}u64,{r[4]}u64,{r[5]}u64,&{r[6:]})')
    (abi/'compact_queries.rs').write_text('[' + ',\n'.join(queries) + ']')
    (abi/'compact_measures.rs').write_text(str(measurements))
    run(1, 'rustc', '--edition=2024', '-Copt-level=3', group/'oracle/bench.rs', '-L', abi,
        '-lstatic=cpindex', '-o', 'bench', env=dict(os.environ, OUT_DIR=str(abi)))
    pairs = []
    for i in range(7):
        pair = {}
        for arm in (['rust', 'k'] if i % 2 == 0 else ['k', 'rust']):
            timer = [shutil.which('time')]
            mac = platform.system() == 'Darwin'
            timer += ['-l'] if mac else ['-f', '%M']
            start = time.monotonic_ns()
            result = subprocess.run(timer + ['./bench', arm], cwd=work, capture_output=True, text=True, check=True)
            wall = time.monotonic_ns() - start
            ns, digest, count = map(int, result.stdout.split())
            peak = int(next(line.split()[0] for line in result.stderr.splitlines()
                            if not mac or 'maximum resident set size' in line))
            pair[arm] = dict(queries=count, query_ns=ns, process_ns=wall, peak_kib=peak//1024 if mac else peak,
                             checksum=digest)
        assert pair['rust']['queries'] == pair['k']['queries'] == len(bands)*500
        assert pair['rust']['checksum'] == pair['k']['checksum']
        print(pair, flush=True)
        pairs.append(pair)
    result = dict(**identity, workload='measured compact bands', queries=count,
                  pairs=pairs, median_ratio=statistics.median(p['k']['query_ns']/p['rust']['query_ns'] for p in pairs))
    (work/'baseline.json').write_text(json.dumps(result, indent=2)+'\n')
