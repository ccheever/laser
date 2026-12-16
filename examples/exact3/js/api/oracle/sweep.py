"""Recompute the historical input digest of each kmutate run from Git."""
import csv, hashlib, io, subprocess, tarfile
from pathlib import Path
from functools import lru_cache

@lru_cache(None)
def archive(revision):
    data = subprocess.check_output(['git','archive','--format=tar',revision,'--','.'])
    with tarfile.open(fileobj=io.BytesIO(data)) as tar:
        return {f.name: hashlib.sha256(tar.extractfile(f).read()).hexdigest()
                for f in tar if f.isfile() and
                (f.name.endswith('.lsrk') or f.name.startswith(('vendor/', 'oracle/')))}

def digest(file, pin, revision):
    h = hashlib.sha256((pin+'\n'+file+'\n').encode())
    files = archive(revision)
    assert file in files
    for name in sorted(files):
        if not name.startswith('oracle/km-'):
            h.update((name+'\0'+files[name]+'\n').encode())
    return h.hexdigest()

if __name__ == '__main__':
    with Path('mutation-pins.tsv').open() as stream:
        for row in csv.DictReader(stream,delimiter='\t'):
            revision = row['revision']
            key = digest(row['file'],row['compiler_pin'],revision)
            assert key == row['inputs_sha256'],row
            log = row['log']
            assert archive(revision)[log] == hashlib.sha256(Path(log).read_bytes()).hexdigest(),log
            print(row['file'],key)
