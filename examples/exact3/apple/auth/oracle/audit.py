"""Reproducible kmutate sample. The full named mutation suite is in check.sh."""
import csv,os,subprocess,sys
from pathlib import Path

failed=[]
for group in sys.argv[1:] or ['answer','security','hold','keychain','sheet']:
    count=12 if group=='security' else 8
    out=Path(os.environ['TMPDIR'])/(group+'.tsv')
    out.unlink(missing_ok=True)
    cmd=['kmutate',group+'.lsrk','--root','.', '--run','python3 oracle/focus.py '+group,
         '--max',str(count),'--seed','1','--timeout','1800','--out',str(out)]
    print(*cmd,flush=True)
    result=subprocess.run(cmd)
    print(group, result.returncode,flush=True)
    if out.exists(): print(out.read_text(),flush=True)

    rows=list(csv.DictReader(out.open(),delimiter='\t')) if out.exists() else []
    if result.returncode or len(rows)!=count or any(row['result']!='refused' for row in rows):
        failed.append(group)

if failed:
    sys.exit('Review the mutation results for '+', '.join(failed))
