"""One deterministic kmutate sample per implementation unit."""
from pathlib import Path
import os,subprocess,sys
root=Path(os.environ['TMPDIR'])
for file in sorted(Path('.').glob('*.lsrk')):
    if sys.argv[1:] and file.name not in sys.argv[1:]: continue
    print(file,flush=True)
    out=root/(file.stem+'.tsv')
    p=subprocess.run(['kmutate',file,'--root','.', '--max','1','--seed','19','--jobs','1',
                      '--out',out,'--run','./check.sh replay'])
    print('exit',p.returncode,flush=True)
