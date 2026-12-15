"""Build a scratch workspace, retaining the pinned manifests and tests."""
import re, shutil
from pathlib import Path

def integrate(here, out, root, run, env):
    adapter=here/'oracle/adapter'
    tree=out/'tree'
    shutil.copytree(root,tree,symlinks=True,copy_function=shutil.copyfile,ignore=shutil.ignore_patterns('.git','target'))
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
    replace('value','pub(crate) fn digits(', '/// Why an integer')
    replace('near','use crate::',None)
    rate=re.search(r'const ST_NEAR_PER_BYTE: u64=(\d+)',(here/'types.lsrk').read_text())[1]
    with (out/'abi/st.rs').open('a') as abi:
        abi.write('\npub const NEAR_PER_BYTE:u64='+rate+';\n')
    run('rustc','--edition=2021','--crate-name=st_k','--crate-type=rlib','-O','abi/st.rs','-Lnative=.','-lstatic=st')
    env['CARGO_ENCODED_RUSTFLAGS']='--extern=st_k='+str(out/'libst_k.rlib')+'\x1f-Ldependency='+str(out)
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
