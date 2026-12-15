"""Compare the standalone kernel with the independent complete simulation."""
import subprocess
import sys

rust, k = sys.argv[1:]
ticks = list(range(0, 15)) + [60, 199, 200, 201, 202, 419, 420, 421, 422, 450, 451, 600, 1200, 6000]
out = subprocess.check_output([rust, *map(str, ticks)], text=True)
lines = out.splitlines()
assert len(lines) == len(ticks)
failed = []
for t, line in zip(ticks, lines):
    tick, want = map(int, line.split())
    got = int(subprocess.check_output([k, str(t)], input=b""))
    assert t == tick
    print(t, want, got)
    if got != want:
        failed.append(t)
assert not failed, failed
