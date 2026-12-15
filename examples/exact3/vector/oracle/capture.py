"""Stream the math log through a pipe, saving counts per operation and ULP."""
from collections import Counter
from pathlib import Path
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

work = Path(os.environ['work'])
program = sys.argv[1]
counts = Counter()

def collect(stream):
    for row in stream:
        if row.startswith(b'math\t'):
            counts[row.rstrip()] += 1
        else:
            sys.stderr.buffer.write(row)

with subprocess.Popen([work/program], stdout=subprocess.PIPE, stderr=subprocess.PIPE) as proc:
    with ThreadPoolExecutor(max_workers=1) as pool:
        reader = pool.submit(collect, proc.stderr)
        output = proc.stdout.read()
        reader.result()
    if proc.wait():
        raise SystemExit(f'{program} exited {proc.returncode}')

with (work/'math.log').open('ab') as log:
    for key, count in sorted(counts.items()):
        log.write(key + b'\t%d\n' % count)
sys.stdout.buffer.write(output)
