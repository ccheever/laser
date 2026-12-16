"""Run the reproducible seeded sample against each implementation file."""
from pathlib import Path
import sys, os, csv, subprocess, shutil, tempfile
work=Path(os.environ['TMPDIR'])
copies=tempfile.TemporaryDirectory(prefix='mutant-',dir=work)
stage=Path(copies.name)
for dest in [*Path('.').glob('*.lsrk'),Path('oracle'),Path('vendor')]:
    if dest.is_dir(): shutil.copytree(dest,stage/dest)
    else: shutil.copyfile(dest,stage/dest)
import program, sweeps
program.stage(stage)
shutil.copyfile('../oracle/wasm.js',stage/'wasm.js')
def key(r): return tuple(r[k] for k in ['file','line','was','became'])
with open('mutation-survivors.tsv') as f:
    equivalent={key(r) for r in csv.DictReader(f,delimiter='\t')}
failed=[]
names=sys.argv[1:] or ['admission','forest','geometry','observation','row','visitor','held','visibility','handoff','offsets','hit','document','paint','render',*sorted(sweeps.extras)]
for name in names:
    out=work/(name+'.tsv')
    out.unlink(missing_ok=True)
    replay='python3 -B oracle/mutant.py '+name
    fast=[]
    if name in sweeps.extras or name=='render':
        replay='python3 -B oracle/renderquick.py' if name=='render' else 'python3 -B oracle/quick.py '+name
        fast=['--fast',replay]
        replay+=' full'
    elif name in ('forest','offsets','paint'):
        replay='python3 -B oracle/fast.py '+name
        fast=['--fast',replay]
        replay+=' full'
    else:
        fast=['--fast',replay]
        replay+=' && "$LASER" test exercise.lsrk --pilot-fuel 200000000 --native-timeout-ms 3600000'
    cmd=['kmutate',name+'.lsrk','--root','.', '--run',replay,*fast,
        '--max','40','--seed','1','--timeout','600','--jobs','2','--out',str(out)]
    result=subprocess.run(cmd,cwd=stage)
    if result.returncode not in (0,1) or not out.exists(): raise RuntimeError(name)
    with out.open() as f: rows=list(csv.DictReader(f,delimiter='\t'))
    assert rows
    for row in rows:
        if row['result']=='refused': continue
        if row['result']=='SURVIVED' and key(row) in equivalent: continue
        failed.append(row)
    print(name,len(rows),'trials',flush=True)
    for row in rows:
        if row['result']!='refused': print(row,flush=True)
if failed: raise RuntimeError(failed)
old=sweeps.table.read_text().splitlines()
lines=[line for line in old[1:] if line.split('.lsrk')[0] not in names]
for name in names: lines.extend((work/(name+'.tsv')).read_text().splitlines()[1:])
lines.sort(key=lambda line:line.split('\t')[0])
sweeps.table.write_text('\n'.join([old[0],*lines])+'\n')
sweeps.update(names)
