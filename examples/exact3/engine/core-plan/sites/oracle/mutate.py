"""Sample deterministic faults in each K source and preserve the log per file."""
import csv
import os
from pathlib import Path
import shlex
import subprocess
import sys

FILES = ['clock','panels','visibility','sites','overflow','tags','facts','query']


def mutations(names, folder, run=True):
    env = dict(os.environ, CP_SCHEMA=str(Path('..').resolve()))
    folder.mkdir(exist_ok=True)
    for name in names:
        limit = 12 if name == 'clock' else 3
        path = folder / (name + '.tsv')
        cmd = ['kmutate',name+'.lsrk','--root','.','--run',f'python3 -B oracle/mutant.py {name}',
               '--max',str(limit),'--out',str(path)]
        if run:
            print(cmd,flush=True)
            result = subprocess.run(cmd,env=env)
        rows = list(csv.DictReader(path.open(),delimiter='\t'))
        refused = sum(r['result']=='refused' for r in rows)
        row = dict(command=shlex.join(cmd).replace(str(folder),'$FAULTS'),
                   mutation=name,seeded=len(rows),refused=refused,expected=limit)
        if run:
            row['exit']=result.returncode
        else:
            row['log']=str(path)
        yield row


def passed(row):
    return row.get('exit',0)==0 and row['seeded']==row['refused']==row['expected']


if __name__=='__main__':
    failed=[r['mutation'] for r in mutations(sys.argv[1:] or FILES,Path('oracle/mutations')) if not passed(r)]
    if failed: sys.exit("Check mutation logs for "+", ".join(failed))
