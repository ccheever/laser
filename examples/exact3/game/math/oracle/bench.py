"""Measure once per process on Darwin. ru_maxrss is reported in bytes."""
import os
from pathlib import Path

digests = []
for arm in ('rust', 'k'):
    path = Path(arm+'.sample')
    with path.open('w') as output:
        pid = os.fork()
        if pid == 0:
            os.dup2(output.fileno(), 1)
            os.execv('./bench', ['./bench', arm])
        _, status, usage = os.wait4(pid, 0)
        assert status == 0
    sample = path.read_text().strip()
    digests.append(sample.split()[-1])
    print(sample, usage.ru_maxrss, 'bytes peak RSS')
assert digests[0] == digests[1]
