"""Look-ahead diagnostic worker, never an implementation speed result."""
import json
import os
import subprocess as sp
import time
import sys
from pathlib import Path
from data_edit import R, worker
from ordinary_env import clean_environment


def main():
    safe = clean_environment()
    os.environ.clear()
    os.environ.update(safe)
    sys.path.insert(0, str(R))
    import laser
    import names
    names.AT_ONCE[0] = 2
    actual = laser.compiled
    phases = {}
    processes = []
    main_ = laser.main
    for name in ('known', 'promised', 'objects'):
        original = getattr(laser, name)
        def timed(*args, _original=original, _name=name, **kwargs):
            before = time.perf_counter()
            result = _original(*args, **kwargs)
            phases[_name] = phases.get(_name, 0.) + (time.perf_counter() - before) * 1000
            return result
        setattr(laser, name, timed)
    popen = sp.Popen
    class Process(popen):
        def __init__(self, command, *args, **kwargs):
            self.started = time.perf_counter()
            native = 'clang' in Path(command[0]).name
            self.kind = 'compile' if native and '-c' in command else 'link' if native and '-r' in command else Path(command[0]).name
            self.optimization = [str(x) for x in command if str(x).startswith('-O')]
            super().__init__(command, *args, **kwargs)
        def communicate(self, *args, **kwargs):
            result = super().communicate(*args, **kwargs)
            processes.append({'kind': self.kind, 'ms': (time.perf_counter() - self.started) * 1000, 'optimization_flags': self.optimization, 'exit_status': self.returncode})
            return result
    sp.Popen = Process
    folder, source = map(Path, sys.argv[1:3])
    def counted(*args, **kwargs):
        count = actual(*args, **kwargs)
        (folder / 'compiled.json').write_text(json.dumps({'native_compiles': count}))
        return count
    laser.compiled = counted
    def measured():
        phases.clear()
        processes.clear()
        started = time.perf_counter()
        try:
            return main_()
        finally:
            (folder / 'phases.json').write_text(json.dumps({'total_ms': (time.perf_counter() - started) * 1000, 'phases': phases, 'processes': processes}))
    laser.main = measured
    worker(folder, source, 'ordinary')


if __name__ == '__main__':
    main()
