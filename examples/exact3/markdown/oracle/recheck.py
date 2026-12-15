"""Verify the fixes for accepted kmutate faults using the exact recorded edits."""
import csv
import os
import re
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

def replay(row):
    name,line,column,old,new=row
    key=f"{name}:{line}:{column}"
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
        root=Path(tmp)/'test'
        for src in [*Path('.').glob('*.lsrk'),Path("vendor/base/text.lsrk"),
                    *Path('oracle').glob("*.lsrk"),*Path('oracle').glob("*.py"),
                    Path('oracle/wasm.js'),Path('oracle/vectors.bin.gz')]:
            dest=root/src
            dest.parent.mkdir(parents=True,exist_ok=True)
            shutil.copyfile(src,dest)
        target=root/name
        lines=target.read_text().splitlines(keepends=True)
        i,j=int(line)-1,int(column)-1
        if lines[i][j:j+len(old)]!=old:
            raise ValueError(f"stale mutation {key}")
        lines[i]=lines[i][:j]+new+lines[i][j+len(old):]
        target.write_text("".join(lines))
        p=subprocess.run([sys.executable,"oracle/fault.py"],cwd=root,text=True,
                         stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        witness=re.search(r"Error: (?:guard )?status \d+ failed (?:test|case) \d+|RuntimeError:.*",p.stdout)
        if p.returncode and witness:
            print(key,witness[0],flush=True)
            return 1
        print(key,"SURVIVED" if p.returncode==0 else p.stdout[-750:],flush=True)
        return 0

if __name__=='__main__':
    with open('oracle/mutation-tests.tsv') as f:
        rows=list(csv.reader(f,delimiter='\t'))[1:]
    with ThreadPoolExecutor(max_workers=min(4,int(os.environ.get("MD_JOBS","4")))) as pool:
        killed=sum(pool.map(replay,rows))
    print(f"refused {killed}/{len(rows)} previously accepted mutations")
    if not rows or killed!=len(rows):raise SystemExit(1)
