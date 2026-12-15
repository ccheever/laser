"""Repeat the default kmutate sample on a minimal copy of the plan join."""
import argparse
import csv
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from replay import parts, src

parser = argparse.ArgumentParser()
parser.add_argument('--verify', action='store_true')
parser.add_argument('--jobs', type=int, default=2)
parser.add_argument('--run', default='python3 texts/oracle/mutant.py')
parser.add_argument('files', nargs='*')
args = parser.parse_args()
out = Path(tempfile.mkdtemp(prefix='texts-faults.',dir=os.environ.get('TMPDIR')))
print(out, flush=True)
root = out/'plan'
for name in [*(p+'.lsrk' for p in parts), *('oracle/'+f for f in [
        'capacity.py','capacity.c','replay.py','replay.lsrk','mutant.py','vectors.bin'])]:
    target = (root/'texts'/name).resolve()
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(src/name,target)
for file in args.files or sorted(p.name for p in src.glob('*.lsrk')):
    result = out/Path(file).with_suffix('.tsv')
    proc = subprocess.run(['kmutate','texts/'+file,'--root','.','--jobs',str(args.jobs),
                           '--run',args.run,'--out',result],cwd=root)
    with result.open() as stream:
        rows = list(csv.DictReader(stream,delimiter='\t',quoting=csv.QUOTE_NONE))
    assert len(rows)==40 and all(r['result'] in ('refused','SURVIVED') for r in rows)
    if proc.returncode and not any(r['result']=='SURVIVED' for r in rows):
        proc.check_returncode()

if args.verify:
    from campaign import verify
    print(verify(out))
