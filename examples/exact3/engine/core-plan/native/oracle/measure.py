"""Append one process's peak resident memory in KiB to its stdout."""
import os
import sys

pid = os.posix_spawn(sys.argv[1], sys.argv[1:], os.environ)
_, status, usage = os.wait4(pid, 0)
if status:
    raise SystemExit(os.waitstatus_to_exitcode(status))
rss = usage.ru_maxrss
print((rss + 1023) // 1024 if sys.platform == 'darwin' else rss)
