"""Standalone replay driver used on the isolated copies created by kmutate."""
import json, os, subprocess, sys, tempfile
from pathlib import Path

def joined():
    return '\n'.join(Path(p+'.lsrk').read_text() for p in Path('sources').read_text().splitlines())

def cases():
    return '\n'.join(Path('oracle',p+'.lsrk').read_text() for p in ['vectors','cases','hold_cases'])

if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as directory:
        p=Path(directory)/'probe.lsrk'
        p.write_text(joined()+'\n'+cases())
        result=subprocess.run([os.environ['LASER'],'test',p,'--json'],stdout=subprocess.PIPE,text=True)
        print(result.stdout[-1500:])
        sys.exit(result.returncode)
