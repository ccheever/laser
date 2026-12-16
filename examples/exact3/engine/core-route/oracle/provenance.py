"""Name what a mutation sweep ran on (review item 6, WORKAROUNDS sweep rule 3).

Record, from the crate directory right after a sweep:
    python3 oracle/provenance.py FILE.lsrk [...] > oracle/kmutate-provenance.tsv
Verify (check.sh does this instead of sweeping again):
    python3 oracle/provenance.py --verify

A recorded sweep holds while every hash in its row still matches: the swept
file, the other K files, the tests and vectors, the vendored K, the check
scripts, the compiler pin and the compiler binary.
"""
import hashlib, os, shutil, subprocess, sys
from pathlib import Path

HEADER = ['file', 'git_head', 'compiler_pin', 'laser_sha256', 'file_sha256', 'other_k_sha256',
          'tests_and_vectors_sha256', 'vendor_sha256', 'check_scripts_sha256']


def digest(paths):
    h = hashlib.sha256()
    for p in sorted(paths):
        h.update(str(p).encode() + b'\0' + Path(p).read_bytes() + b'\0')
    return h.hexdigest()


def row(name):
    laser = Path(shutil.which(os.environ['LASER'])).resolve()
    pin = os.getenv('K_PIN') or os.environ['LASER_PIN']
    tests = sorted(Path('oracle').glob('*test*.lsrk')) + [Path('oracle/vectors.txt')]
    vendor = sorted(Path('vendor').rglob('*.lsrk'))
    others = sorted(p for p in Path('.').glob('*.lsrk') if p.name != name)
    script = [Path('oracle/check.py'), Path('oracle/replay.py'), Path('order')]
    head = subprocess.run(['git', 'rev-parse', '--short=10', 'HEAD'], text=True, capture_output=True).stdout.strip()
    return [name, head, pin, digest([laser])[:16], digest([name])[:16], digest(others)[:16],
            digest(tests)[:16], digest(vendor)[:16], digest(script)[:16]]


def verify(path='oracle/kmutate-provenance.tsv'):
    lines = Path(path).read_text().splitlines()
    assert lines[0].split('\t') == HEADER, 'provenance header'
    recorded = [l.split('\t') for l in lines[1:] if l]
    swept = {r[0] for r in recorded}
    k_files = {p.name for p in Path('.').glob('*.lsrk')}
    stale = []
    for r in recorded:
        now = row(r[0])
        # The commit may move on. Every input hash must not.
        changed = [HEADER[i] for i in range(2, len(HEADER)) if r[i] != now[i]]
        if changed:
            stale.append(dict(file=r[0], changed=changed))
    return dict(files=sorted(swept), unswept=sorted(k_files - swept), stale=stale,
                current=not stale and swept == k_files)


if __name__ == '__main__':
    if sys.argv[1:] == ['--verify']:
        result = verify()
        print(result)
        sys.exit(0 if result['current'] else 1)
    print('\t'.join(HEADER))
    for name in sys.argv[1:]:
        print('\t'.join(row(name)))
