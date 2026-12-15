"""Build a scratch workspace, retaining the pinned manifests and tests."""
import re, shutil
from pathlib import Path

def integrate(here, out, root, run, env):
    adapter=here/'oracle/adapter'
    tree=out/'tree'
    shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    src=tree/'game/scene-text/src'
    def replace(module,start,end,fragment=None):
        f=src/(module+'.rs')
        text=f.read_text()
        a=text.index(start)
        b=text.index(end,a) if end else len(text)
        f.write_text(text[:a]+(adapter/((fragment or module)+'.rs')).read_text()+'\n'+text[b:])
    replace('lex','pub fn lex(',None)
    replace('parse','pub(crate) fn is_ident(', '/// What a refusal of a key')
    replace('edit','pub fn canonical_path(', '/// The file a path')
    run('rustc','--edition=2021','--crate-name=st_k','--crate-type=rlib','-O','abi/st.rs','-Lnative=.','-lstatic=st')
    env['CARGO_ENCODED_RUSTFLAGS']='--extern=st_k='+str(out/'libst_k.rlib')
    env['CARGO_TARGET_DIR']=str(out/'integrated')
    env['CARGO_PROFILE_DEV_DEBUG']='0'
    totals={}
    for name in ['exact-game-scene-text','exact-game-lantern-isle']:
        raw=run('cargo','test','--offline','--locked','-p',name,'--','--test-threads=1',cwd=tree/'game')
        rows=re.findall(r'test result: ok. (\d+) passed; (\d+) failed; (\d+) ignored;',raw)
        totals[name]=dict(zip(['passed','failed','ignored'],(sum(map(int,col)) for col in zip(*rows))))
        assert totals[name]['passed']>0 and totals[name]['failed']==0
        print(name,totals[name],flush=True)
    return totals
