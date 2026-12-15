"""Rebuild the mutated copy and replay all committed traces as a native executable."""
from pathlib import Path
import os, re, resource, subprocess, tempfile
g=Path.cwd()
data=Path(os.environ.get("PAGES_DATA",g.parent/'vendor/game/data'))
o=g/'oracle'
def read(p): return p.read_text()
projection=os.environ.get('PAGES_PROJECTION')=='1'
if projection:
    src=subprocess.check_output(['python3','store.py',str(g),'--source'],cwd=o,text=True)
else:
    src=read(data/'text.lsrk')+read(data/'digest.lsrk')
    src+=''.join(read(g/f) for f in read(g/'join').split())
    production=src
    src+=''.join(read(o/(f+'.lsrk')) for f in ('replay','map_replay','edges','order','boundaries'))
    src+=subprocess.check_output(['python3','generate.py'],cwd=o,text=True)
tests=re.findall(r'^pub fn (test_gc_pages_\w+)\(\) -> (bool|u32):',src,re.M)
assert len(tests)>=(10 if projection else 53)
src+='\npub fn verify_pages() -> u32:\n\tfacets fuel\n'
for i,(name,ty) in enumerate(tests,1):
    cond='not '+name+'()' if ty=='bool' else name+'()!=0'
    src+=f'\tif {cond}: return {i}\n'
src+='\treturn 0\n'
with tempfile.TemporaryDirectory() as w:
    Path(w,'vectors.lsrk').write_text(src)
    # A mutated loop can spin inside the native child of laser run.
    # Bound CPU in each child as well as the launcher.
    resource.setrlimit(resource.RLIMIT_CPU, (6, 7))
    output=subprocess.check_output([os.environ['LASER'],'run','vectors.lsrk','--entry','verify_pages'],cwd=w,text=True,timeout=30)
    print(output)
    assert output.strip()=='0',output

if os.environ.get('PAGES_CELLS')=='1':
    with tempfile.TemporaryDirectory() as w:
        subprocess.run([os.environ['LASER'],'build',g/'cells.lsrk','--release','--target=wasm32','--lean','-o',Path(w)/'pages.wasm'],cwd=w,check=True,timeout=30)
        subprocess.run(['node',o/'cell_wasm.mjs'],cwd=w,check=True,timeout=10)

if os.environ.get('PAGES_KEYS')=='1':
    with tempfile.TemporaryDirectory() as w:
        Path(w,'pages.lsrk').write_text(production)
        subprocess.run([os.environ['LASER'],'build','pages.lsrk','--release','--target=wasm32','--lean','-o','pages.wasm'],cwd=w,check=True,timeout=30)
        subprocess.run(['node',o/'key_wasm.mjs'],cwd=w,check=True,timeout=10)
