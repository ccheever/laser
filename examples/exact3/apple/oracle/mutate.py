"""Re-run from apple/, with kmutate on PATH. Limit concurrent heavy builds."""
import os, sys, shutil, subprocess
from pathlib import Path
tmp=Path(os.environ['TMPDIR'])
stage=tmp/'mutation_source'
stage.mkdir(exist_ok=True)
for target in [*Path('.').glob('*.lsrk'),Path('oracle'),Path('vendor')]:
    if target.is_dir():
        shutil.copytree(target,stage/target,dirs_exist_ok=True)
    else:
        shutil.copyfile(target,stage/target)
for name in sys.argv[1:] or ['accessibility','revision','link_table','links','seek','identifiers','cursor','identifier_io','admission']:
    out=tmp/(name+'.tsv')
    args=['kmutate',name+'.lsrk','--root','.', '--run','python3 -B oracle/mutant.py '+name,
          '--max','40','--seed','1','--timeout','60','--jobs','2','--out',str(out)]
    print(' '.join(args),flush=True)
    result=subprocess.run(args,cwd=stage)
    print(name, result.returncode, flush=True)
