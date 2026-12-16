"""Hash the effective transitive program and all inputs to the sweep."""
from pathlib import Path
import hashlib, os, re, sys
from fault import select

def digest(data):
    return hashlib.sha256(data).hexdigest()

def files(paths):
    return digest(''.join(f'{path} {digest(Path(path).read_bytes())}\n'
                          for path in sorted(map(str,paths))).encode())

fields='file sha256 compiler vectors scripts shared vendor'.split()
def fingerprint(path):
    unit=select(path)
    body,_,tests=unit.partition('pub fn test_')
    assert tests
    vectors=['oracle/'+n for n in ('stamp.lsrk','vectors.txt','canvas.txt',
                                  'publication-wire.json','float-fixture.json')]
    scripts=['oracle/'+n for n in ('audit.sh','fingerprint.py','fault.py','checked.py',
                                  'join.py','replay.py','float_cases.py','contract.c')]
    shared=files(['sources.order','rows.lsrk'])
    return [str(path),digest(path.read_bytes()),os.environ['K_PIN'],
            digest((files(vectors)+tests).encode()),files(scripts),
            digest((shared+body).encode()),files(Path('vendor').rglob('*.lsrk'))]

if __name__=='__main__':
    print('\t'.join(fingerprint(Path(sys.argv[1]))))
