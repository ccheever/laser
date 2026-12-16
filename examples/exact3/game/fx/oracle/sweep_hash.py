"""Fingerprint one kmutate input tree without hashing the sweep's own output."""
from pathlib import Path
import hashlib,os,sys

def inputs(root):
    for pattern in ('*.lsrk','order','vendor/**/*','shaders/*','oracle/*.lsrk',
                    'oracle/vectors/*','oracle/source.py','oracle/owner.py',
                    'oracle/owner_test.rs','oracle/join.py','oracle/sweep.py',
                    'oracle/sweep.sh','oracle/mutations.tsv'):
        for file in root.glob(pattern):
            if file.is_file():
                yield file.relative_to(root)

def fingerprint(root,name,pin):
    blob=(root/name).read_bytes()
    source=hashlib.sha256(blob).hexdigest()
    h=hashlib.sha256(f'{pin}\0{name}\0{source}\0'.encode())
    for path in sorted(inputs(root)):
        h.update(str(path).encode()+b'\0'+hashlib.sha256((root/path).read_bytes()).digest())
    return '\t'.join((name,pin,source,h.hexdigest()))

if __name__=='__main__':
    for name in sys.argv[1:]:
        print(fingerprint(Path('.'),name,os.environ.get('K_PIN') or os.environ['LASER_PIN']))
