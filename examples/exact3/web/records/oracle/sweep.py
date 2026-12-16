"""Stage the same join for each independent kmutate copy."""
from pathlib import Path
import tempfile, os, shutil, subprocess, sys
os.environ['WEB_RECORDS_SHARED']=str(Path('../shared').resolve())
files=sorted(Path('.').glob('*.lsrk'))
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
    root=Path(d)/'input'
    root.mkdir()
    for path in files+[Path('../types.lsrk')]: shutil.copy(path,root/path.name)
    for folder in ('oracle','vendor','repro'): shutil.copytree(folder,root/folder)
    for name in sys.argv[1:] or files:
        result=Path(os.environ['TMPDIR'])/(str(name)+'.tsv')
        result.unlink(missing_ok=True)
        subprocess.run(['kmutate',root/name,'--root',root,'--max','40','--jobs','2',
            '--fast','python3 -B oracle/mutate.py '+str(name),
            '--run','python3 -B oracle/mutate.py all','--out',result],check=False)
        if not result.is_file(): raise RuntimeError(name)
if not sys.argv[1:]:
    subprocess.run([sys.executable,'-B','oracle/summary.py'],check=True)
