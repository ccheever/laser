"""Re-harvest the crate lead's four Rust fixtures for the Frames calls."""
from pathlib import Path
import os,subprocess as sp,sys
here=Path(__file__).resolve().parent
sys.path.insert(0,str(here.parent/'adapter'))
from artifacts import artifacts
base=here.parents[2]/'oracle/base'
game=Path(os.environ['RUST_TREE'])/'game'
built=sp.check_output(['cargo','build','--offline','--locked','--release','-p','exact-game-core','--message-format=json'],cwd=game,text=True)
lib,paths=artifacts(built,'exact-game-core')
for name in ('breaks','held','projection','recording'):
    sp.run([sys.executable,'-B',base/(name+'_fixture.py')],check=True)
    file=Path(name+'.rs')
    file.write_bytes((base/file).read_bytes())
    flags=['-Cdebug-assertions=yes'] if name in ('held','recording') else []
    sp.run(['rustc','--edition=2021','-O','-Coverflow-checks=yes',*flags,'--extern',lib,*paths,file,'-o',name],env=dict(os.environ,CARGO_PKG_NAME='exact-game-core'),check=True)
    result=sp.run(['./'+name],capture_output=True,check=True)
    for suffix,data in (('-input',result.stderr),('',result.stdout)):
        path=Path(name+suffix+'.txt')
        path.write_bytes(data)
        assert data==(base/path).read_bytes(),path
    print(name,len(result.stdout.splitlines()),'Rust output words matched')
