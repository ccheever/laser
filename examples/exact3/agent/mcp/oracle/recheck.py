"""Rebuild the particular kmutate survivors in scratch after adding tests."""
import csv
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

def read(path):
    with open(path) as f:
        yield from csv.DictReader(f,delimiter='\t')

def key(row):
    return tuple(row[k] for k in ('file','line','was','became'))

def main():
    same={key(row) for row in read('mutation-survivors.tsv')}
    with tempfile.TemporaryDirectory() as d:
        w=Path(d)/'copy'
        shutil.copytree('.',w)
        def check():
            p=subprocess.run([sys.executable,'-B','oracle/fault.py'],cwd=w,capture_output=True)
            if p.stderr or p.returncode not in (0,1):
                raise RuntimeError(p.stderr.decode()[-1200:])
            return p.returncode
        if check(): raise AssertionError('unchanged copy failed')
        for table in sys.argv[1:]:
            for row in read(table):
                if row['result']!='SURVIVED': continue
                file,line,before,after=key(row)
                if key(row) in same:
                    print(*key(row),'equivalent',sep='\t',flush=True)
                    continue
                path=w/file
                lines=Path(file).read_text().splitlines(keepends=True)
                i=int(line)-1
                assert lines[i].strip()==row['source'] and before in lines[i],row
                # If the operator occurs more than once, check each position.
                positions=0
                start=0
                while (pos:=lines[i].find(before,start))>=0:
                    if before.isalnum() and (
                        (pos and (lines[i][pos-1].isalnum() or lines[i][pos-1]=='_'))
                        or lines[i][pos+len(before):][:1].isalnum()
                        or lines[i][pos+len(before):].startswith('_')
                    ):
                        start=pos+len(before)
                        continue
                    positions+=1
                    changed=lines.copy()
                    changed[i]=lines[i][:pos]+after+lines[i][pos+len(before):]
                    path.write_text(''.join(changed))
                    result=check()
                    print(*key(row),'refused' if result else 'SURVIVED',pos,sep='\t',flush=True)
                    start=pos+len(before)
                    if not result: raise AssertionError(row)
                assert positions,row
                path.write_text(''.join(lines))
if __name__=='__main__':
    main()
