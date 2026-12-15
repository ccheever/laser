import json
import os
import random
import statistics
import sys


def measure(work, oracle, link):
    os.environ['XCLI_BUILD'] = str(work)
    link('bench.rs', 'bench', '-L', '.', '-lstatic=manual')
    samples = []
    for i in range(15):
        order = ['rust', 'prepared', 'matched', 'project', 'control']
        if i % 2:
            order.reverse()
        sample = {}
        for name in order:
            cmd = [str(work/'bench'), 'rust' if name == 'control' else name]
            with (work/'timing').open('w') as output:
                pid = os.posix_spawn(cmd[0], cmd, os.environ,
                                     file_actions=[(os.POSIX_SPAWN_DUP2, output.fileno(), 1)])
                _, status, usage = os.wait4(pid, 0)
            assert status == 0
            ns, count, rows, table = map(int, (work/'timing').read_text().split())
            if not samples and len(sample) == 0:
                expected = count
            assert count == expected
            rss = usage.ru_maxrss if sys.platform == 'darwin' else usage.ru_maxrss * 1024
            sample[name] = dict(ns=ns, rss_bytes=rss)
        print(json.dumps(sample), flush=True)
        samples.append(sample)
    output = dict(compiler=os.environ["K_PIN"], exact3=os.environ["EXACT3_PIN"],
                  samples=samples, loops=100, verbs=rows, output_bytes=expected,
                  grammar_bytes=table, workload="help::verb on all operation rows")
    rng = random.Random(20261215)
    median = statistics.median
    pairs = [('prepared','rust'),('project','rust'),('control','rust'),
             ('matched','rust'),('prepared','matched'),('project','matched')]
    for name, ref in pairs:
        changes = [(r[name]['ns'] / r[ref]['ns'] - 1)*100 for r in samples]
        if ref != 'rust':
            name += '_vs_' + ref
        boot = sorted(median(rng.choices(changes, k=len(samples))) for _ in range(10000))
        output[name] = dict(percent=median(changes), low=boot[249], high=boot[9749])
        print(name, output[name])
    (oracle / 'bench.json').write_text(json.dumps(output, indent=2) + '\n')
