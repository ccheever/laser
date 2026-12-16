"""Use a disposable crate copy for every check, including all receipt writes."""
import json,os,shutil,subprocess,sys
from pathlib import Path
source=Path.cwd().resolve()
scratch=Path(os.environ['S']).resolve()
if source in (scratch,*scratch.parents):
    raise SystemExit("PC_SCRATCH must be outside the source directory")
mode=sys.argv[1:]
if mode not in ([],['bench'],['extended'],['k-only']):raise SystemExit("expected bench, extended, k-only or no argument")
dest=scratch/('result-'+(mode or ['check'])[0])
if dest in (source,*source.parents):raise SystemExit("unsafe result directory")
if dest.exists():shutil.rmtree(dest)
shutil.copytree(source,dest,ignore=shutil.ignore_patterns('.git','__pycache__'))
for path in [dest/'evidence.json',*dest.glob('oracle/*.json'),dest/'oracle/bench.txt']:
    if path.name not in ('audit.json','targeted.json','target-vectors.json'):path.unlink(missing_ok=True)
print("Receipts under",dest,flush=True)
result=subprocess.run([sys.executable,'oracle/check.py',*mode],cwd=dest)
# Preserve runnable command templates without recording a host's directory layout.
paths={str(dest):'$CRATE',str(scratch):'$S'}
for key in ('LASER','RUST_TREE','CARGO_TARGET_DIR','LASER_CACHE_DIR'):
    if os.getenv(key):paths[os.environ[key]]='$'+key
for path in [dest/'evidence.json',*dest.glob('oracle/*.json')]:
    if not path.exists():continue
    text=path.read_text()
    for name in sorted(paths,key=len,reverse=True):
        text=text.replace(name,paths[name])
    json.loads(text)
    path.write_text(text)
sys.exit(result.returncode)
