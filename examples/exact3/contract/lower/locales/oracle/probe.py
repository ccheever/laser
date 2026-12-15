"""Replay private entry points through the same adapter as the Cargo suites."""
import os, shutil, sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).parent/'adapter'))
from install import install, array

def replay(work, driver, run, vectors):
    probe=work/'probe'
    probe.mkdir()
    for path in work.glob('*.rs'):
        shutil.copy(path,probe)
    (probe/'vectors.rs').rename(probe/'lib.rs')
    install(probe)
    # Give the fixture access to K's constant choices and opaque kind.
    media=probe/'media.rs'
    code=media.read_text().replace('struct Literal(u64)','struct Literal(pub u64)')
    for name in ['PRELOAD','CROSS']:
        code+=array(name,'media','CL_LOCALES_'+name)
    for name in ['PRELOAD','CROSS']:
        code=code.replace('const '+name+':','pub(crate) const '+name+':')
    media.write_text(code)
    driver('probe',probe/'lib.rs')
    trace=probe/'trace'
    trace.mkdir()
    raw=run('./probe-driver',log='probe',extra=dict(os.environ,CL_LOCALES_TRACE=str(trace)))
    assert raw==vectors.read_text(), 'adapter drift, inspect probe.log'
    modules=sorted(p.name for p in trace.iterdir())
    assert modules==['formats','frames','intersect','live_time','media','strings']
    print('Adapter replay',len(raw.splitlines()),modules,flush=True)
    return dict(vectors=len(raw.splitlines()),modules=modules)
