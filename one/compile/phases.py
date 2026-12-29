"""Research driver for exact optimized parts builds, with optional --prefix.

Writes timing to --report. Invocation startup is measured by the caller.
"""
import argparse
import json
import resource
import subprocess as sp
import sys
import time
from pathlib import Path

R = Path(__file__).resolve().parents[2] / 'r'


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--prefix', action='store_true', help='reproduce withdrawn, unsound PCH experiment; not for ordinary builds')
    p.add_argument('--report', type=Path, required=True)
    p.add_argument('args', nargs=argparse.REMAINDER)
    a = p.parse_args()
    sys.path.insert(0, str(R))
    import laser
    from prefix import command
    phases = {'compile_ms': 0., 'link_ms': 0., 'prefix_ms': 0., 'front_ms': 0.}
    spans = []
    popen, known = sp.Popen, laser.known
    class Timed(popen):
        def __init__(self, cmd, *args, **kwargs):
            self.phase = 'compile_ms' if '-c' in cmd else 'link_ms' if '-r' in cmd else None
            if self.phase == 'compile_ms' and a.prefix:
                before = time.perf_counter()
                cmd = command(cmd)
                phases['prefix_ms'] += (time.perf_counter() - before) * 1000
            self.started = time.perf_counter()
            super().__init__(cmd, *args, **kwargs)
        def communicate(self, *args, **kwargs):
            result = super().communicate(*args, **kwargs)
            if self.phase:
                ended = time.perf_counter()
                phases[self.phase] += (ended - self.started) * 1000
                if self.phase == 'compile_ms':
                    spans.append((self.started, ended))
            return result
    def frontend(*args, **kwargs):
        start = time.perf_counter()
        result = known(*args, **kwargs)
        phases['front_ms'] += (time.perf_counter() - start) * 1000
        return result
    sp.Popen, laser.known = Timed, frontend
    sys.argv = [str(R / 'laser.py'), *a.args]
    try:
        return laser.main()
    finally:
        if spans:
            phases['compile_ms'] = (max(x[1] for x in spans) - min(x[0] for x in spans)) * 1000
        phases['self_peak_rss_kib'] = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / (1024 if sys.platform == 'darwin' else 1)
        phases['max_child_rss_kib'] = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss / (1024 if sys.platform == 'darwin' else 1)
        a.report.write_text(json.dumps(phases))


if __name__ == '__main__':
    sys.exit(main())
