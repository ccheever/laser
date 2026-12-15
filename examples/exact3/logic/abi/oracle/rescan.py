"""Reapply one archived kmutate survivor at a time in a private crate copy."""
import concurrent.futures
import csv
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

root=Path.cwd()
output=Path(os.environ['CARGO_TARGET_DIR']).resolve()
output.mkdir(parents=True,exist_ok=True)

def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter='\t',quoting=csv.QUOTE_NONE))

def command(module):
    cmd=[sys.executable,'oracle/mutate.py']
    # The native boundary probe holds the inputs larger than the Pilot
    # replay buffers (16 MiB framing), so every codec module runs it.
    cmd.append('owner' if module in ('session.lsrk','owner.lsrk') else 'header')
    return cmd

def probe(row):
    name=row['file']
    with tempfile.TemporaryDirectory(dir=output) as temp:
        dest=Path(temp)/'abi'
        shutil.copytree(root,dest)
        path=dest/name
        text=path.read_text().splitlines(keepends=True)
        index=int(row['line'])-1
        old=row['was']
        new=row['became']
        if new=='(removed)': new=''
        if text[index].strip()!=row['source'].strip():
            raise ValueError(f'Update fault location for {name} line {index+1}')
        if old not in text[index]:
            raise ValueError(f'No {old!r} in {text[index]!r}')
        text[index]=text[index].replace(old,new,1)
        path.write_text(''.join(text))
        p=subprocess.run(command(name),cwd=dest,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=600)
        # Compilation errors and timeouts are not evidence of a test failure.
        if p.returncode and not any(s in p.stdout for s in (
                'vector group failed:', 'panicked at', 'SIGABRT', 'SIGILL', 'SIGTRAP', 'trap:', 'out of bounds')):
            print(p.stdout[-900:],flush=True)
            raise RuntimeError(row)
        return 'refused' if p.returncode else 'SURVIVED'

if __name__=='__main__':
    faults=rows(Path('oracle/retest.tsv'))
    if len(sys.argv)>1:
        faults=[f for f in faults if f['file'] in sys.argv[1:]]
    if not faults:
        sys.exit('no faults selected')
    subprocess.run([sys.executable,'oracle/mutate.py','header','owner'],check=True)
    missed=[]
    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
        for fault,result in zip(faults,pool.map(probe,faults)):
            print(result,fault['file'],fault['line'],fault['was'],fault['became'],flush=True)
            if result!='refused': missed.append(fault)
    print(f'{len(faults)-len(missed)} of {len(faults)} refused')
    if missed: sys.exit(1)
