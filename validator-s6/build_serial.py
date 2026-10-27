#!/usr/bin/env python3
"""Build this package's imports in order; never run two Lean compiler jobs."""
import os
import re
import subprocess
import sys
import ctypes
import signal
import struct
import tempfile
import time
from pathlib import Path

PACKAGE = Path(__file__).resolve().parent


def run_checked(command, cwd, env):
    """Monitor only the process launched here and its recorded descendants."""
    lib = ctypes.CDLL('/usr/lib/libproc.dylib') if sys.platform == 'darwin' else None
    def descendants(pid):
        if lib is None:
            return []
        buf = ctypes.create_string_buffer(4096)
        count = lib.proc_listchildpids(pid, buf, len(buf))
        return list(struct.unpack('i' * max(count, 0), buf.raw[:max(count, 0)*4]))
    def rss(pid):
        if lib is None:
            return 0
        # proc_taskinfo begins with virtual_size and resident_size (two u64s).
        buf = ctypes.create_string_buffer(1024)
        size = lib.proc_pidinfo(pid, 4, 0, buf, len(buf))
        return struct.unpack_from('QQ', buf.raw)[1] if size >= 16 else 0
    with tempfile.TemporaryFile(mode='w+') as output:
        process = subprocess.Popen(command, cwd=cwd, env=env, stdout=output, stderr=output)
        recorded = {process.pid}
        peak = 0
        while process.poll() is None:
            for pid in tuple(recorded):
                recorded.update(descendants(pid))
            for pid in recorded:
                used = rss(pid)
                peak = max(peak, used)
                if used > 40 * 1024**3:
                    os.kill(pid, signal.SIGTERM)
                    process.terminate()
                    process.wait()
                    raise RuntimeError(f'stopped recorded PID {pid}: RSS {used} exceeds 40 GiB')
            time.sleep(0.1)
        output.seek(0)
        return process.returncode, output.read(), peak


def build(targets):
    seen = set()
    env = {**os.environ, 'LEAN_NUM_THREADS': '1'}

    def visit(module):
        if module in seen or not (module == 'S6' or module.startswith('S6.')):
            return
        seen.add(module)
        source = PACKAGE / (module.replace('.', '/') + '.lean')
        for dependency in re.findall(r'^import (S6(?:\.[A-Za-z0-9_.]+)?)$', source.read_text(), re.M):
            visit(dependency)
        code, output, peak = run_checked(['lake', 'build', module], PACKAGE, env)
        if code:
            Path('/tmp/sc-s6surf-build-failure.log').write_text(output)
            print(output[-5000:])
            raise SystemExit(code)
        print(f'built {module}; monitored peak {peak / 1024**3:.2f} GiB', flush=True)

    for target in targets:
        visit(target)


if __name__ == '__main__':
    build(sys.argv[1:] or ['S6'])
