"""Build in an isolated workspace. Leave every test path and Cargo lock intact."""
from pathlib import Path
import os, shutil

def prepare(root, rust, work):
    dest=work/'workspace'
    if not dest.exists():
        shutil.copytree(rust,dest,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    crate=dest/'engine/core-link'
    src=crate/'src'
    for name in ('lib.rs','predicates.rs'):
        text=(rust/'engine/core-link/src'/name).read_text()
        if name=='lib.rs':
            # Keep the forbid on every handwritten source, including the adapter.
            text+='\nmod bridge;\n'
        else:
            start=text.index('pub fn plan_uses_images(')
            end=text.index('\n}',start)
            text=text[:text.index('{',start)+1]+'''
    let kinds: Vec<_> = p.nodes.iter().map(|n| n.node_type).collect();
    crate::bridge::ffi::cl_plan_uses_images(&kinds).unwrap()'''+text[end:]
        (src/name).write_text(text)
    (src/'bridge.rs').write_text('pub(crate) use cl_abi::ffi;\n')
    return dest

def integrate(root,rust,work,run,evidence):
    dest=prepare(root,rust,work)
    abi=work/'abi'
    run(3,'rustc','--edition=2021','--crate-type=rlib','--crate-name=cl_abi','-O','abi/cl.rs',
        '-Lnative=abi','-lstatic=cl','-o','abi/libcl_abi.rlib')
    os.environ.update(CL_ABI=str(abi),RUSTC_WORKSPACE_WRAPPER=str(root/'oracle/adapter/compiler.py'))
    import re
    log=run(3,'cargo','test','--offline','--locked','--no-fail-fast','-p','exact-core-link',
            '-p','exact-core-products',cwd=dest,scope='mixed adapter, not a whole-crate bypass')
    counts=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
    assert counts
    evidence['rungs']['3'][-1].update(zip(('passed','failed','ignored'),map(sum,zip(*[map(int,c) for c in counts]))))
