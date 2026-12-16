"""Run kmutate on the actual K files with a minimal copy of the plan join."""
from pathlib import Path
import csv, os, shutil, subprocess, sys

src = Path(__file__).resolve().parents[1]

def campaign(destination, names):
    # Exclude other groups' large oracle datasets from each fault's copy.
    dest = Path(destination)
    dest.mkdir(exist_ok=True)
    root = dest/'plan'
    for folder in ('', 'schema', 'generated', 'code', 'values', 'texts', 'vendor/base',
                   'semantics','semantics/oracle','semantics/oracle/adapter'):
        out = root/folder
        out.mkdir(exist_ok=True, parents=True)
        for p in (src.parent/folder).glob('*'):
            if p.suffix in ('.lsrk','.gz') or p.name == 'audit.py':
                shutil.copyfile(p, out/p.name)
    for name in names:
        group = Path(name).stem
        if group=='redecode':
            from link import dependencies
            (root/'semantics/oracle/prerequisites.lsrk').write_text(dependencies())
        path = dest/(group+'.tsv')
        # Seed 57 samples both the first-region split and the overflow guard.
        driver='python3 semantics/oracle/audit.py '+group
        cmd = [os.getenv('KMUTATE','kmutate'), name, '--root','..','--jobs','2',
               '--seed','57' if group=='topology' else '1','--max','40','--timeout','120','--out',str(path),
               '--fast',driver,'--run',driver+' full']
        print('Seeding',name,flush=True)
        run = subprocess.run(cmd,cwd=root/'semantics',stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        print(run.stdout,flush=True)
        assert run.returncode in (0,1) and path.exists(),name
        with path.open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        assert rows and all(r['result'] in ('refused','SURVIVED') for r in rows),name
        assert bool(run.returncode)==any(r['result']=='SURVIVED' for r in rows),name

if __name__=='__main__':
    campaign(Path(sys.argv[1]).resolve(),sys.argv[2:] or (src/'order').read_text().split())
