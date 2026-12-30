"""Judge smoke test. Build single-fault submissions and replay their first failures."""
import os
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parent
MUTATIONS = [
    ('bad feedback', 'tint + printed + 1', 'tint + src[i] + 1', 'got'),
    ('capacity too soon', 'total += d.length;',
     'total += d.length; if (total > cap) return NO_ROOM;', 'returned -8 expected -7'),
    ('live tint', 'old[s[row]]', 's[pot_index(s[row]) + 1]', 'state'),
    ('wrong total width', 'if (total > cap)', 'if ((int32_t)total < 0) return BAD_SPAN; if (total > cap)',
     'returned -7 expected -8'),
    ('guard write', 'written += d.length;', 'q[cap] ^= 1; written += d.length;', 'guard'),
    ('trap', 'return BAD_SIZE;', '__builtin_trap();', 'worker stopped')
]


def main():
    os.chdir(ROOT)
    source = Path('reference.c').read_text()
    with tempfile.TemporaryDirectory(dir=ROOT) as d:
        for i, (name, old, new, symptom) in enumerate(MUTATIONS):
            assert source.count(old) == 1
            lib = str(Path(d)/('%d.dylib' % i))
            subprocess.run(['clang', '-O3', '-mcpu=native', '-dynamiclib', '-x', 'c',
                            '-', '-o', lib], input=source.replace(old, new), text=True, check=True)
            cmd = [sys.executable, 'check.py', lib, '10', '31415']
            for phase in ('test', 'replay'):
                p = subprocess.run(cmd, text=True, capture_output=True, timeout=25)
                if p.returncode != 1 or symptom not in p.stdout:
                    sys.exit(name + ' ' + phase + ' unexpected result\n' +
                             p.stdout[:2000] + p.stderr[-1000:])
                if phase == 'test':
                    first = p.stdout.splitlines()[0]
                    cmd = shlex.split(p.stdout.splitlines()[1].split('replay: ', 1)[1])
                elif first != p.stdout.splitlines()[0]:
                    sys.exit(name + ' failed to reproduce')
            print('replayed', name, '-', first[:150], flush=True)


if __name__ == '__main__':
    main()
