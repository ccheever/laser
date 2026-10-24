#!/usr/bin/env python3
"""Interleaved A/B timing on bench/input.exact: median user+sys CPU ms (microsecond
rusage) and max RSS of each binary. Usage: python3 -I tools/ab.py binA binB [...] rounds"""
import os, sys, statistics
bins = sys.argv[1:-1] if len(sys.argv) > 3 else sys.argv[1:]
rounds = int(sys.argv[-1]) if len(sys.argv) > 3 else 9
env = dict(os.environ, LEXER_INPUT='bench/input.exact')
res = {b: [] for b in bins}
rss = {b: [] for b in bins}
for _ in range(rounds):
    for b in bins:
        pid = os.fork()
        if pid == 0:
            fd = os.open('/dev/null', os.O_WRONLY); os.dup2(fd, 1)
            os.execve(b, [b], env)
        _, status, ru = os.wait4(pid, 0)
        res[b].append((ru.ru_utime + ru.ru_stime) * 1000)
        rss[b].append(ru.ru_maxrss / 1048576)
for b in bins:
    print(f'{b}: median {statistics.median(res[b]):.1f} ms  min {min(res[b]):.1f}  rss {statistics.median(rss[b]):.1f} MB')
