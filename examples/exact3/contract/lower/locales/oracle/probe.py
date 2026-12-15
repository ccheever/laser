"""Replay private entry points through the same adapter as the Cargo suites."""
import os, re, resource, shutil, subprocess, sys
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
    # Inject a runtime fault switch at each ABI boundary in this fixture.
    entries=set()
    def wrap(match):
        key=match[1]
        entries.add(key)
        return f'crate::skip::invoke("{key}",||{match[0]})'
    for name in ['lib','strings','media','formats','frames','intersect','live_time']:
        path=probe/(name+'.rs')
        code=re.sub(r'cl_ffi::(cl_\w+)\([^;]*?\)\s*\.unwrap\(\)',wrap,path.read_text())
        if name=='lib': code+='\nmod skip;\n'
        path.write_text(code)
    shutil.copy(Path(__file__).with_name('skip.rs'),probe)
    driver('probe',probe/'lib.rs')
    trace=probe/'trace'
    trace.mkdir()
    calls=probe/'calls'
    calls.mkdir()
    raw=run('./probe-driver',log='probe',extra=dict(os.environ,CL_LOCALES_TRACE=str(trace),CL_CALLS=str(calls)))
    assert raw==vectors.read_text(), 'adapter drift, inspect probe.log'
    modules=sorted(p.name for p in trace.iterdir())
    assert modules==['formats','frames','intersect','live_time','media','strings']
    print('Adapter replay',len(raw.splitlines()),modules,flush=True)
    assert entries=={f.name for f in calls.iterdir()}
    resource.setrlimit(resource.RLIMIT_CORE,(0,resource.getrlimit(resource.RLIMIT_CORE)[1]))
    for key in sorted(entries):
        fault=subprocess.run(['./probe-driver'],env=dict(os.environ,CL_SKIP=key),
                             stdout=subprocess.PIPE,stderr=subprocess.PIPE,cwd=work,timeout=60)
        assert f'omitted {key}'.encode() in fault.stderr,key
        assert fault.returncode or fault.stdout!=raw.encode(), f'bypass accepted: {key}'
    print('Adapter omissions refused',len(entries),flush=True)
    return dict(vectors=len(raw.splitlines()),modules=modules,omissions_refused=sorted(entries))
