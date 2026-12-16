"""Bounded per-file sample. Save raw results under the target directory."""
import subprocess, os
from pathlib import Path
from quick import files, fingerprint
dest=Path(os.environ['CARGO_TARGET_DIR'])/'artifacts'/'sweep2'
dest.mkdir(exist_ok=True)
stamp=fingerprint()
print(stamp,flush=True)
(dest/'fingerprint').write_text(stamp+'\n')
for f in files():
    print(f,flush=True)
    cmd=['kmutate',str(f),'--root','.','--max','8','--jobs','1','--run','python3 -B oracle/quick.py','--out',str(dest/(f.stem+'.tsv'))]
    p=subprocess.run(cmd)
    print('exit',p.returncode,flush=True)
