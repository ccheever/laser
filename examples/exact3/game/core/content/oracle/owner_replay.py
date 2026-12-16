"""Compile the native owner unchanged into a portable history replay."""
from pathlib import Path
import os,subprocess
oracle=Path(os.environ["GROUP"])/"oracle"
src=Path('sealed.lsrk').read_text()+(oracle/'owner_replay.lsrk').read_text()
Path('driver.lsrk').write_text(src)
count=0
for row in Path('vectors').read_text().splitlines():
    op,*fields=row.split()
    if op=='origins':
        setup,current,_,observed,opened,loaded,*_=map(int,fields)
        assert current==observed==opened==loaded
        args=(0,0,setup,current,0,0)
    elif op=='sealed':
        kind,setup,current,fill,digest,size,first,last,*_=map(int,fields)
        assert size==setup and first==last==fill
        args=(kind,digest,setup,current,fill,1)
    else:
        continue
    call=', '.join(f'{key}: {value}' for key,value in zip('kind digest setup current fill has'.split(),args))
    src+=f'pub fn test_gc_content_owner_{count}() -> bool:\n\tfacets no_gc, fuel\n\treturn gc_content_owner_replay({call})==0\n'
    count+=1
assert count==int(Path('owner.count').read_text())>=11
Path('tests.lsrk').write_text(src)
laser=os.environ['LASER']
log=subprocess.check_output([laser,'test','tests.lsrk'],text=True)
print(log,end='',flush=True)
assert f'{count}/{count} passed' in log
Path('tests.log').write_text(log)
subprocess.run([laser,'build','driver.lsrk','--release','--lean','--target=wasm32','-o','driver.wasm'],check=True)
subprocess.run(['node',oracle/'owner_replay.mjs'],check=True)
