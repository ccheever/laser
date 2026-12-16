"""Identify the exact replay corpus of a supplemental kmutate sample."""
import hashlib
import os
import sys
from pathlib import Path
from replay import program

def corpus_key(module,pin):
    h=hashlib.sha256()
    def add(name,data):
        h.update(name.encode()+b'\0'+len(data).to_bytes(8,'little')+data)
    add('compiler',pin.encode())
    add('joined replay',program([module]).encode())
    driver=Path('oracle/check.py').read_text()
    add('replay driver',driver[driver.index('def run('):driver.index("if 'build' not in sys.argv:")].encode())
    for path in [Path(module+'.lsrk'),Path('oracle',module+'.txt'),Path('oracle',module+'_test.lsrk'),
                 Path('oracle/replay.py'),Path('check.sh'),
                 *sorted(Path('vendor').rglob('*.lsrk'))]:
        if path.exists():add(path.as_posix(),path.read_bytes())
    return h.hexdigest()

if __name__=='__main__':
    pin=os.environ['K_PIN']
    for module in sys.argv[1:]:
        assert module in Path('modules').read_text().split()
        print(module,pin,corpus_key(module,pin),sep='\t')
