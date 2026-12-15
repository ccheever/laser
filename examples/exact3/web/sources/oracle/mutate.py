"""One deterministic kmutate sample per implementation unit."""
from pathlib import Path
import os,shutil,subprocess,sys
root=Path(os.environ['CARGO_TARGET_DIR'])/'websources-mutation'
root.mkdir(exist_ok=True)
os.environ['TMPDIR']=str(root)
shutil.copyfile('../types.lsrk',root/'types.lsrk')
failed=[]
import resources
(root/'providers.lsrk').write_text(resources.providers())
for file in sorted(Path('.').glob('*.lsrk')):
    if sys.argv[1:] and file.name not in sys.argv[1:]: continue
    print(file,flush=True)
    out=root/(file.stem+'.tsv')
    p=subprocess.run(['kmutate',file,'--root','.', '--max','1','--seed','19','--jobs','1',
                      '--out',out,'--run','./check.sh replay'])
    if p.returncode:
        failed.append(file.name)
if failed:
    sys.exit('Unresolved mutation runs for '+', '.join(failed))
