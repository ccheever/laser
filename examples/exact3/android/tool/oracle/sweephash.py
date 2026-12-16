"""Hash what a mutation sweep of one K file ran on.

usage: python3 -B oracle/sweephash.py FILE GROUP   (run in the crate copy)

The hash covers the program oracle/sample.py joins for GROUP (the K under
test, its K tests and the committed vectors replayed into them), every
vendored file and the sample driver itself. The compiler pin is recorded
beside it in oracle/mutations/sweep/MANIFEST.tsv. Two sweeps with the same
hash and pin ran the same check on the same K.
"""
import hashlib, os, sys
from pathlib import Path

def digest(file, group):
    sys.path.insert(0, 'oracle')
    text = Path('oracle/sample.py').read_text()
    scope = {'__name__': 'sweephash'}
    exec(compile(text.replace('\ncheck(sys.argv[1])', '\n'), 'oracle/sample.py', 'exec'), scope)
    program = '\n'.join(scope['focused'](group))
    h = hashlib.sha256()
    for part in (program, Path(file).read_text(), text):
        h.update(part.encode()); h.update(b'\0')
    for path in sorted(Path('vendor').rglob('*.lsrk')):
        h.update(str(path).encode()); h.update(path.read_bytes())
    return h.hexdigest()

if __name__ == '__main__':
    print(digest(sys.argv[1], sys.argv[2]))
