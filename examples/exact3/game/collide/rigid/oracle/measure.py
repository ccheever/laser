"""Report the benchmark child's peak RSS in bytes for either supported OS."""
import os
import sys

pid = os.fork()
if pid == 0:
    os.execl(sys.argv[1], sys.argv[1])
_, status, usage = os.wait4(pid, 0)
if status:
    raise SystemExit(os.waitstatus_to_exitcode(status))
unit = 1 if sys.platform == 'darwin' else 1024
print(f'{usage.ru_maxrss * unit} maximum resident set size (bytes)')
