"""Replay exactly the kmutate survivors against the expanded Wasm cases."""
import csv
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time

root=Path(__file__).resolve().parents[2]
files=sys.argv[1:] or [root/'catalog/oracle/kmutate.tsv']
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
    tree=Path(tmp)/'cli'
    tree.mkdir()
    for name in ['GROUPS.tsv','shared.lsrk']:
        shutil.copy(root/name,tree/name)
    for folder in ['manual','parse','catalog','oracle','vendor']:
        shutil.copytree(root/folder,tree/folder)
    def check():
        return subprocess.run(['./catalog/check.sh','sample'],cwd=tree,capture_output=True,text=True)
    base=check()
    assert base.returncode==0,(base.stdout,base.stderr)
    print('file\tline\twas\tbecame\tresult\tseconds',flush=True)
    for table in files:
        with open(table) as f:
            for r in csv.DictReader(f,delimiter='\t',quoting=csv.QUOTE_NONE):
                if r['result']!='SURVIVED':
                    continue
                filename,i,before,after=[r[k] for k in ('file','line','was','became')]
                path=tree/filename
                assert path.resolve().parent==tree/'catalog'
                source=path.read_text()
                lines=source.splitlines(keepends=True)
                n=int(i)-1
                assert lines[n].strip()==r['source'] and lines[n].count(before)>=1, r
                if before in ('or','and'):
                    assert (' '+before+' ') in lines[n]
                    lines[n]=lines[n].replace(' '+before+' ',' '+after+' ',1)
                else:
                    assert lines[n].count(before)==1, r
                    lines[n]=lines[n].replace(before,after,1)
                path.write_text(''.join(lines))
                start=time.monotonic()
                test=check()
                path.write_text(source)
                elapsed=time.monotonic()-start
                # A build failure or unrelated command failure is not a comparison.
                if test.returncode and 'AssertionError' not in test.stderr and 'RuntimeError: unreachable' not in test.stderr:
                    raise RuntimeError((r,test.stdout,test.stderr))
                print(filename,i,before,after,'refused' if test.returncode else 'SURVIVED',
                      round(elapsed,1),sep='\t',flush=True)
