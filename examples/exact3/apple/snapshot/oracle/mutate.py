"""Run the reproducible seeded sample against each implementation file."""
from pathlib import Path
import sys, os, csv, subprocess, shutil, tempfile
work=Path(os.environ['TMPDIR'])
copies=tempfile.TemporaryDirectory(prefix='mutant-',dir=work)
stage=Path(copies.name)
for dest in [*Path('.').glob('*.lsrk'),Path('oracle'),Path('vendor')]:
    if dest.is_dir(): shutil.copytree(dest,stage/dest)
    else: shutil.copyfile(dest,stage/dest)
import program
program.stage(stage)
shutil.copyfile('../oracle/wasm.js',stage/'wasm.js')
def key(r): return tuple(r[k] for k in ['file','line','was','became'])
with open('mutation-survivors.tsv') as f:
    equivalent={key(r) for r in csv.DictReader(f,delimiter='\t')}
failed=[]
for name in sys.argv[1:] or ['admission','forest','geometry','observation','row','visitor','held','visibility','handoff','offsets','hit','document','paint']:
    out=work/(name+'.tsv')
    out.unlink(missing_ok=True)
    cmd=['kmutate',name+'.lsrk','--root','.', '--run','python3 -B oracle/mutant.py '+name,
        '--max','12','--seed','1','--timeout','300','--jobs','1','--out',str(out)]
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
if len(sys.argv)==1:
    tables=sorted(work/(f.stem+'.tsv') for f in Path('.').glob('*.lsrk'))
    lines=[tables[0].read_text().splitlines()[0]]
    for t in tables: lines.extend(t.read_text().splitlines()[1:])
    Path('oracle/mutations.tsv').write_text('\n'.join(lines)+'\n')
