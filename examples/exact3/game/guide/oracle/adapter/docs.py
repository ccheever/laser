"""Run the original Guide doctests with the adapted extern, one at a time."""
import json,os,re,subprocess,sys
from pathlib import Path as P
root=P(os.environ['RUST_TREE'])/'game/guide'
out=P(os.environ['CARGO_TARGET_DIR'])/'port-guide'
os.environ.update(CARGO_PKG_NAME='exact-game-guide',CARGO_MANIFEST_DIR=str(root))
dirs={out}
libs={}
for line in P(sys.argv[1]).read_text().splitlines():
    if not line.startswith('{'):continue
    a=json.loads(line)
    for f in a.get('filenames',[]):
        if f.endswith(('.rlib','.so','.dylib')):dirs.add(P(f).parent)
        if f.endswith('.rlib'):libs[a['target']['name']]=f
args=['rustdoc','--edition=2021','--test','src/lib.rs','--crate-name','exact_game_guide','--test-args=--test-threads=1']
for path in sorted(dirs):args+=['-L','dependency='+str(path)]
libs['exact_game_guide']=str(out/'libexact_game_guide.rlib')
for name,f in sorted(libs.items()):
    if name.startswith(('exact_game_','exact_gpu_')):args+=['--extern',name+'='+f]
r=subprocess.run(args,cwd=root,stdout=subprocess.PIPE,text=True)
if r.returncode:sys.exit(r.stdout)
print(int(re.search(r'(\d+) passed;',r.stdout).group(1)))
