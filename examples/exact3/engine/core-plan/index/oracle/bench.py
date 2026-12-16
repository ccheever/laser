"""Time the existing Rust fixture in fresh processes, including RSS on macOS."""
import json
import os
import platform
import random
import re
import statistics
import subprocess
from pathlib import Path

from check import WORK, ROOT, RUST, LASER, evidence, run
from trace import join
from schema import imported_owner


def stats(data):
    rng = random.Random(501)
    samples = sorted(statistics.median(rng.choices(data, k=len(data))) for _ in range(5000))
    return dict(median=statistics.median(data), bootstrap95=[samples[125], samples[4874]])


def measure():
    (WORK / 'types.lsrk').write_bytes(Path('types.lsrk').read_bytes())
    (WORK / 'idx.lsrk').write_text(imported_owner(join()) + Path('index/owner.lsrk').read_text())
    run(1, LASER, 'build', 'idx.lsrk', '--release', '--lean', '--owner', 'CpSizeIndex',
        '--emit-abi', 'abi', '--static-lib', 'abi/libcpindex.a')
    # Same keys, initialization, queries and checks. Widen only the timer.
    fixture = Path('oracle/bench.rs').read_text()
    for text in ['let start = Instant::now();', 'let mut index =', 'println!']:
        assert fixture.count(text) == 1
    integrated = fixture.replace('let start = Instant::now();', '').replace(
        'let mut index =', 'let start = Instant::now(); let mut index =').replace(
        'println!', 'drop(index); println!').replace('include!("adapter/index.rs");',
        'include!(concat!(env!("PORT"), "/oracle/adapter/index.rs"));')
    (WORK / 'integrated.rs').write_text(integrated)
    output = {k:v for k,v in evidence.items() if k != 'rungs'}
    for name, path in [('prefix', ROOT/'oracle/bench.rs'), ('integrated', WORK/'integrated.rs')]:
        run(1, 'env', f'PORT={ROOT}', f'OUT_DIR={WORK}/abi', 'rustc', '--edition=2024',
            '-Copt-level=3', path, '-Lnative=abi', '-lstatic=cpindex', '-o', name)
        pairs = []
        digest = None
        for i in range(12):
            arms = ('rust', 'k', 'repeat') if i%2 == 0 else ('k', 'rust', 'repeat')
            row = {}
            for arm in arms:
                mac = platform.system() == 'Darwin'
                flags = ['-l'] if mac else ['-f', '%M']
                result = subprocess.run(['/usr/bin/time', *flags, WORK/name, 'k' if arm=='k' else 'rust'],
                                        check=True, text=True, capture_output=True)
                ns, checksum = map(int, result.stdout.split())
                if digest is None:
                    digest = checksum
                assert digest == checksum
                rss = int(re.search(r'(\d+)\s+maximum resident set size',result.stderr)[1]) if mac else int(result.stderr)*1024
                row[arm] = dict(ns=ns, rss_bytes=rss, checksum=checksum)
            if i:
                print(name, row, flush=True)
                pairs.append(row)
        output[name] = dict(pairs=pairs, rows=16384, queries=200000,
            ratios={arm:stats([p[arm]['ns']/p['rust']['ns'] for p in pairs]) for arm in ('k', 'repeat')},
            peak_rss_bytes={arm:statistics.median(p[arm]['rss_bytes'] for p in pairs) for arm in arms})
        print(output[name]['ratios'])
    Path('index/baseline.json').write_text(json.dumps(output, indent=2)+'\n')
