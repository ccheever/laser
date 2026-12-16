"""Sample one changed source at a time. Reuse the results during normal checks."""
import csv, json, os, shutil, subprocess, sys
from pathlib import Path
import samples

if not sys.argv[1:]: raise SystemExit('specify the changed K file stem, e.g. ./check.sh mutate held')
work=Path(os.environ['TMPDIR'])
stage=work/'mutation_source'
if stage.exists(): shutil.rmtree(stage)
stage.mkdir()
for dest in [*Path('.').glob('*.lsrk'),Path('oracle'),Path('vendor')]:
    if dest.is_dir(): shutil.copytree(dest,stage/dest)
    else: shutil.copyfile(dest,stage/dest)
for path in map(Path,('../types.lsrk','../shared/revisions.lsrk','../oracle/wasm.js','../oracle/test_reports.py')):
    shutil.copyfile(path,(stage/'oracle' if path.name=='test_reports.py' else stage)/path.name)
for name in sys.argv[1:]:
    assert name in ('admission','forest','geometry','held','observation','row','visitor')
    fingerprint=samples.inputs(name)
    out=work/(name+'.tsv')
    out.unlink(missing_ok=True)
    run='python3 -B oracle/mutant.py '+name
    cmd=['kmutate',name+'.lsrk','--root','.', '--fast',run+' fast','--run',run,
         '--max',str(fingerprint['limit']),'--seed',str(fingerprint['seed']),'--timeout','3600',
         '--jobs','2','--out',str(out)]
    result=subprocess.run(cmd,cwd=stage)
    if result.returncode not in (0,1) or not out.exists(): raise RuntimeError(name)
    with out.open() as f: rows=list(csv.DictReader(f,delimiter='\t'))
    print(name,samples.verify(name,rows),flush=True)
    assert fingerprint==samples.inputs(name)
    folder=Path('oracle/samples')
    folder.mkdir(exist_ok=True)
    (folder/(name+'.json')).write_text(json.dumps(dict(inputs=fingerprint,rows=rows),indent=2)+'\n')
