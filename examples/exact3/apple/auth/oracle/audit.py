"""Reproducible kmutate sample. The full named mutation suite is in check.sh."""
import os,subprocess,sys
from pathlib import Path

for group in sys.argv[1:] or ['answer','security','hold','keychain','sheet']:
    out=Path(os.environ['TMPDIR'])/(group+'.tsv')
    cmd=['kmutate',group+'.lsrk','--root','.', '--run','python3 oracle/focus.py '+group,
         '--max','4','--seed','1','--timeout','1800','--out',str(out)]
    print(*cmd,flush=True)
    result=subprocess.run(cmd)
    print(group, result.returncode,flush=True)
    if out.exists(): print(out.read_text(),flush=True)
