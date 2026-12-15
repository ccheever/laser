from pathlib import Path

oracle=Path('patch/oracle')

def install(grid):
    src=grid/'src/simple_inline'
    env=(oracle/'adapter/patch_env.rs').read_text()+'\n'+(oracle/'env_inputs.rs').read_text()
    (src/'patch_env.rs').write_text(env)
    patch=src/'patch.rs'
    x=patch.read_text()
    i=x.index('const MAX_DENSE_ROWS')
    j=x.index('#[allow(clippy::too_many_arguments)]',i)
    placement=(oracle/'inputs.rs').read_text()+'\n'+(oracle/'adapter/place.rs').read_text()
    x=x[:i]+'use alloc::{vec,vec::Vec};\n'+placement+'\n'+x[j:]
    i=x.index('        if let Some(w) = sp.percent_basis[0] {')
    j=x.index('\n    };',i)
    x=x[:i]+'        super::patch_env::recovered(s,tree.style(kids[si]),&sp,None,calc)'+x[j:]
    patch.write_text(x)
