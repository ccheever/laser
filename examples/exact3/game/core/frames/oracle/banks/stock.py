"""Reproduce the Rust loans and observations with the lead's pinned fixtures."""
from pathlib import Path
import os,subprocess as sp,sys
here=Path(__file__).resolve().parent
sys.path.insert(0,str(here.parent/'adapter'))
from artifacts import artifacts
base=here.parents[2]/'oracle/base'
built=sp.check_output(['cargo','build','--offline','--locked','--release','-p','exact-game-core','--message-format=json'],
                      cwd=Path(os.environ['RUST_TREE'])/'game',text=True)
lib,paths=artifacts(built,'exact-game-core')
store,_=artifacts(built,'exact-game-store')
# The wake extractor wants one Store artifact, even in a shared Cargo cache.
Path('links').mkdir()
artifact=Path(store.split('=',1)[1])
Path('links',artifact.name).symlink_to(artifact)
Path('libs').write_text('-Ldependency=links\n')
for name in sys.argv[1:]:
    sp.run([sys.executable,'-B',base/(name+'_fixture.py')],check=True)
    file=Path(name+'.rs')
    file.write_bytes((base/file).read_bytes())
    flags=['-Cdebug-assertions=yes'] if name=='scopetable' else []
    sp.run(['rustc','--edition=2021','-O','-Coverflow-checks=yes',*flags,'--extern',lib,'--extern',store,*paths,file,'-o',name],
           env=dict(os.environ,CARGO_PKG_NAME='exact-game-core'),check=True)
    result=sp.run(['./'+name],capture_output=True,check=True)
    for suffix,data in (('-input',result.stderr),('',result.stdout)):
        path=Path(name+suffix+'.txt')
        path.write_bytes(data)
        assert data==(base/path).read_bytes(),path
    print(name,len(result.stdout.split()),'Rust output words matched',flush=True)
