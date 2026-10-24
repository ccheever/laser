"""Five interleaved runs; wait4 CPU avoids Darwin time(1)'s 10 ms quantization.
Usage: python3 micro.py before-binary after-binary plain-c-binary
"""
import json
import os
from pathlib import Path
import statistics
import subprocess
import sys

binaries = dict(zip(['before', 'after', 'plain_c'], sys.argv[1:]))
rows = []
for mode, byte_count in [('push', 20000000), ('extend', 20000000), ('concat', 600000)]:
    names = ['before', 'after'] + ([] if mode == 'concat' else ['plain_c'])
    for i in range(5):
        for name in names if i % 2 == 0 else names[::-1]:
            p = subprocess.Popen([binaries[name]], env=dict(os.environ, MODE=mode), stdout=subprocess.PIPE)
            output = p.stdout.read()
            _, status, usage = os.wait4(p.pid, 0)
            p.returncode = os.waitstatus_to_exitcode(status)
            assert p.returncode == 0 and int(output) == byte_count
            cpu = usage.ru_utime + usage.ru_stime
            rows.append(dict(mode=mode, arm=name, cpu_ms=cpu*1000, ns_per_byte=cpu*1e9/byte_count,
                             rss_bytes=usage.ru_maxrss, iteration=i))
medians = {mode: {name: statistics.median(r['ns_per_byte'] for r in rows if r['arm']==name and r['mode']==mode)
                  for name in binaries if any(r['arm']==name and r['mode']==mode for r in rows)}
           for mode in ['push', 'extend', 'concat']}
result = dict(records=rows, medians_ns_per_byte=medians, load=os.getloadavg())
Path(__file__).with_name('micro.json').write_text(json.dumps(result, indent=2)+'\n')
print(json.dumps(medians, indent=2))
