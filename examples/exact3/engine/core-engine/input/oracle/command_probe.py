"""Compile the queue converter against the pinned engine's own payload types."""
import shutil

def exercise(tree,work,libs,run):
    text=(tree/'engine/core-engine/src/state.rs').read_text()
    types=text[text.index('/// Ordered host command'):text.index('/// Viewport constraints')]
    (work/'command_types.rs').write_text(types)
    shutil.copy('oracle/adapter/queue.rs',work/'command_adapter.rs')
    shutil.copy('oracle/queue_probe.rs',work)
    args=[]
    for parent in sorted({p.parent for p in libs.values()}):
        args+=['-L','dependency='+str(parent)]
    for name in ('exact_core','exact_scene'):
        args+=['--extern',name+'='+str(libs[name])]
    run('rustc','--edition=2021','-O','queue_probe.rs','-L','abi','-lstatic=commands',*args,cwd=work)
    pending,resolved=map(int,run(work/'queue_probe',cwd=work).split())
    assert (pending,resolved)==(4,13)
    return dict(pending=pending,resolved=resolved)
