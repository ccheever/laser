"""Fresh process per sample. Measure only the validation loop inside it."""
import json
import os
import sys
import tempfile


def pairs(exe):
    def sample(arm):
        with tempfile.TemporaryFile() as stream:
            pid = os.fork()
            if pid == 0:
                os.dup2(stream.fileno(), 1)
                os.execv(exe, [str(exe), arm])
            _, status, usage = os.wait4(pid, 0)
            assert status == 0, status
            stream.seek(0)
            elapsed, count = map(int, stream.read().split())
            return dict(ns=elapsed, accepted=count,
                        peak_bytes=usage.ru_maxrss * (1 if sys.platform == 'darwin' else 1024))

    for i in range(7):
        order = ['rust', 'k'] if i % 2 == 0 else ['k', 'rust']
        row = {name: sample(name) for name in order + ['control']}
        assert len({arm['accepted'] for arm in row.values()}) == 1
        print(json.dumps(row), flush=True)
