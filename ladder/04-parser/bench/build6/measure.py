"""Interleave five runs of preserved native binaries, checking bytes first.
Run from the repository root: python3 .../measure.py before after label
The raw time(1) CPU is coarse on Darwin; wait4 also records precise rusage.
"""
import hashlib
import json
import os
from pathlib import Path
import re
import statistics
import subprocess
import sys
import tempfile

before, after, label = sys.argv[1:]
root = Path(__file__).resolve().parents[4]
bench = root / 'ladder/04-parser/bench'
env = dict(os.environ, LEXER_INPUT=str(bench / 'input.exact'))
records = []
with tempfile.TemporaryDirectory(prefix='laser-build6-') as work:
    work = Path(work)
    golden = (bench / 'golden.json').read_bytes()
    for name, binary in [('before', before), ('after', after)]:
        with (work / 'output').open('wb') as output:
            subprocess.run([binary], env=env, stdout=output, check=True)
        data = (work / 'output').read_bytes()
        assert data == golden, (label, name, 'golden mismatch')
    for i in range(5):
        pair = [('before', before), ('after', after)]
        if i % 2:
            pair.reverse()
        for name, binary in pair:
            with (work / 'time').open('wb') as timing:
                p = subprocess.Popen(['/usr/bin/time', '-l', binary], env=env,
                                     stdout=subprocess.DEVNULL, stderr=timing)
                _, status, usage = os.wait4(p.pid, 0)
                p.returncode = os.waitstatus_to_exitcode(status)
            raw = (work / 'time').read_text()
            if p.returncode != 0:
                assert 'sysctl kern.clockrate: Operation not permitted' in raw, raw
            m = re.search(r'([\d.]+) real\s+([\d.]+) user\s+([\d.]+) sys', raw)
            rss_match = re.search(r'(\d+)\s+maximum resident set size', raw)
            rss = int(rss_match[1]) if rss_match else usage.ru_maxrss
            records.append(dict(iteration=i, arm=name, time_cpu_ms=1000*(float(m[2])+float(m[3])),
                                rusage_cpu_ms=1000*(usage.ru_utime+usage.ru_stime),
                                rss_bytes=rss, rss_source='time' if rss_match else 'wait4 (time sysctl denied)', raw_time=raw))
summary = {name: {key: statistics.median(r[key] for r in records if r['arm'] == name)
                  for key in ['time_cpu_ms', 'rusage_cpu_ms', 'rss_bytes']}
           for name in ['before', 'after']}
result = dict(label=label, before=before, after=after, output='byte-identical to golden.json',
              input_sha256=hashlib.sha256((bench/'input.exact').read_bytes()).hexdigest(),
              load=os.getloadavg(), records=records, medians=summary)
(bench / 'build6' / (label+'.json')).write_text(json.dumps(result, indent=2)+'\n')
print(label, json.dumps(summary))
