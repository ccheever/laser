"""Sweep one changed file. Preserve the output for review before recording."""
import csv, os, subprocess, sys
from pathlib import Path

def sweep(group):
    assert group in Path("sources").read_text().splitlines() and "/" not in group
    out=Path(os.environ['TMPDIR'])/(group+'.tsv')
    if out.exists(): sys.exit(f'Review or move {out} first')
    cmd=['kmutate',group+'.lsrk','--root','.', '--fast','python3 -B oracle/focus.py '+group,
         '--run','python3 -B oracle/replay.py','--max','40','--jobs','2',
         '--seed','1','--timeout','1800','--out',str(out)]
    print(*cmd,flush=True)
    subprocess.run(cmd,check=True)
    with out.open() as src: rows=list(csv.DictReader(src,delimiter='\t'))
    assert len(rows)==40 and all(row['result']=='refused' for row in rows),out

if __name__=='__main__':
    if len(sys.argv)!=2: sys.exit('usage: python3 -B oracle/audit.py NAME_WITHOUT_EXTENSION')
    sweep(sys.argv[1])
