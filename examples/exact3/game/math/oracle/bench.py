"""Measure once per process on Darwin. ru_maxrss is reported in bytes."""
import os
from pathlib import Path

digests = []
for arm in ('rust', 'k'):
    path = Path(arm+'.sample')
    with path.open('w') as output:
        actions = [(os.POSIX_SPAWN_DUP2, output.fileno(), 1)]
        pid = os.posix_spawn('./bench', ['./bench', arm], os.environ, file_actions=actions)
        _, status, usage = os.wait4(pid, 0)
        assert status == 0
    sample = path.read_text().strip()
    digests.append(sample.split()[-1])
    print(sample, usage.ru_maxrss, 'bytes peak RSS')
assert digests[0] == digests[1]
