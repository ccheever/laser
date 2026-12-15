"""One warm pair and nine alternating pairs, one process per observation."""
import json
import os
from pathlib import Path
import platform
import statistics
import sys


def sample(driver, language, repeats):
    reader, writer = os.pipe()
    pid = os.posix_spawn(str(driver), [str(driver), 'bench', language, str(repeats)],
                         os.environ, file_actions=[(os.POSIX_SPAWN_DUP2, writer, 1)])
    os.close(writer)
    with os.fdopen(reader) as pipe:
        row = pipe.read()
    _, status, usage = os.wait4(pid, 0)
    assert os.waitstatus_to_exitcode(status) == 0
    elapsed, digest, calls, largest, total = map(int, row.split())
    rss = usage.ru_maxrss if sys.platform == 'darwin' else usage.ru_maxrss * 1024
    return dict(elapsed_ns=elapsed, peak_rss_bytes=rss, checksum=digest, calls=calls,
                max_result_capacity=largest, batch_result_capacity=total)


def benchmark(driver, evidence, workload='owned history JS and scoped CSS over oracle/vectors.tsv'):
    pairs = []
    for i in range(10):
        order = ['rust', 'k'] if i % 2 == 0 else ['k', 'rust']
        pair = {lang: sample(driver, lang, 1024) for lang in order}
        assert pair['rust']['checksum'] == pair['k']['checksum'] != 0
        assert pair['rust']['calls'] == pair['k']['calls']
        print('warm' if not i else 'pair', i, json.dumps(pair), flush=True)
        if i:
            pairs.append(pair)
    medians = {}
    for key in ['elapsed_ns', 'peak_rss_bytes']:
        medians[key] = {lang: statistics.median(p[lang][key] for p in pairs) for lang in order}
    report = dict(workload=workload,
                  host=platform.platform(), compiler_pin=evidence['compiler_pin'],
                  rust_pin=evidence['rust_pin'], rustc=evidence['rustc'],
                  medians=medians, samples=pairs)
    controls(driver, report)
    Path('baseline.json').write_text(json.dumps(report, indent=2)+'\n')
    print(medians)


def controls(driver, report):
    # Second-smallest to second-largest of nine pairs. The central seven
    # cover a continuous population median with 492/512 probability under
    # independent sampling. Shared-host timings can be correlated.
    ratios = sorted(p['k']['elapsed_ns']/p['rust']['elapsed_ns'] for p in report['samples'])
    report['paired_ratio'] = dict(min=ratios[0], low=ratios[1], median=ratios[4],
                                  high=ratios[7], max=ratios[8])
    noise = []
    for i in range(9):
        pair = [sample(driver, 'rust', 1024) for _ in range(2)]
        assert all(p['checksum'] == report['samples'][0]['rust']['checksum'] for p in pair)
        noise.append([p['elapsed_ns'] for p in pair])
        print('rust control', i+1, noise[-1])
    report['rust_rust_elapsed_ns'] = noise
    print(report['paired_ratio'])
