import json, os, re, subprocess, sys
from pathlib import Path
w=Path(sys.argv[1])
root=Path(os.environ['RUST_TREE'])/'game'
cases=(root/'camera/tests/camera.rs').read_text()
views=re.search(r'fn check_frame\(.*?let views = (\[.*?\]);', cases,re.S)[1]
(w/'views.rs').write_text(views)
libs=[f for line in (w/'cargo.jsonl').read_text().splitlines() for f in json.loads(line).get('filenames',[])]
args=['-Ldependency='+p for p in sorted({str(Path(f).parent) for f in libs})]
for name in ['exact_game_core','exact_game_camera']:
    args+=['--extern',name+'='+next(f for f in libs if Path(f).name.startswith('lib'+name) and f.endswith('.rlib'))]
os.environ['VIEWS']=str(w/'views.rs')
subprocess.run(['rustc','--edition=2021','oracle/rect.rs',*args,'-o',w/'rect'],check=True)
with (w/'rect.tsv').open('w') as f:
    subprocess.run([w/'rect'],check=True,stdout=f)
