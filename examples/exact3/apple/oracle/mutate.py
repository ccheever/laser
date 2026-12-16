"""Re-run from apple/, with kmutate on PATH. Limit concurrent heavy builds."""
import csv, os, sys, shutil, subprocess, samples
from pathlib import Path
tmp=Path(os.environ['TMPDIR'])
stage=tmp/'mutation_source'
if stage.is_dir():
    shutil.rmtree(stage)
stage.mkdir()
def key(row):
    return tuple(row[k] for k in ('file','line','was','became'))
with open('mutation-survivors.tsv') as stream:
    equivalent={key(row) for row in csv.DictReader(stream, delimiter='\t')}
for target in [*Path('.').glob('*.lsrk'),Path('oracle'),Path('vendor'),Path('shared')]:
    if target.is_dir():
        shutil.copytree(target,stage/target,dirs_exist_ok=True)
    else:
        shutil.copyfile(target,stage/target)
for name in sys.argv[1:] or samples.names:
    if name not in samples.names: raise ValueError(name)
    out=tmp/(name+'.tsv')
    if samples.lookup(name,stage,tmp):
        print('Matching local sweep',name,flush=True)
    else:
        out.unlink(missing_ok=True)
        cmd='python3 -B oracle/mutant.py '+name
        args=['kmutate',name+'.lsrk','--root','.', '--run',cmd,
              '--max','40','--seed','1','--timeout','3600','--jobs','2','--out',str(out)]
        # Only the persistent cursor requires a native owner driver.
        if name!='cursor': args.extend(['--fast',cmd+' fast'])
        print(' '.join(args),flush=True)
        result=subprocess.run(args,cwd=stage)
        if result.returncode not in (0,1) or not out.exists():
            raise RuntimeError(f'kmutate could not exercise {name}')
    with out.open() as stream:
        rows=list(csv.DictReader(stream,delimiter='\t'))
    if not rows:
        raise RuntimeError(f'no faults sampled for {name}')
    for row in rows:
        if row['result']=='refused': continue
        if row['result']=='SURVIVED' and key(row) in equivalent: continue
        raise RuntimeError(row)
    samples.save(name,stage,tmp)
    print(name, len(rows), 'faults accounted for',flush=True)
