import os, shutil, subprocess, re
from pathlib import Path
from bench import binding

HERE=Path(__file__).parent

def adapt(ws,command,debug_only=False):
    work=ws.mirror('adapted')
    src=work/'layout/api/src'
    with (src/'lib.rs').open('a') as f:
        f.write('\nmod list_wire;\n')
    shutil.copyfile(HERE.parent/'wire.rs',src/'list_wire.rs')
    path=src/'space.rs'
    orig=path.read_text()
    values=orig[orig.index('#[derive(Clone, Copy, Debug, Default, Eq)]'):orig.index('impl ConstraintSpace')]
    values+=orig[orig.index('#[derive',orig.index('impl Hash for ConstraintSpace')):orig.index('/// Values by id')]
    path.write_text((HERE/'space.rs').read_text().replace('// VALUES',values))
    path=src/'lanes.rs'
    orig=path.read_text()
    values=orig[orig.index('/// Stride'):orig.index('/// Persistent chunked')]
    values+=orig[orig.index('/// Sparse checkpoint'):orig.index('pub(crate) trait LanesTable')]
    path.write_text((HERE/'lane_view.rs').read_text().replace('// VALUES',values))
    for module in ['child_list']:
        if (HERE/(module+'.rs')).exists():
            shutil.copyfile(HERE/(module+'.rs'),src/(module+'.rs'))
    for package in ('api','grid'):
        for file in (ws.RUST/f'layout/{package}/tests').rglob('*.rs'):
            assert file.read_bytes()==(work/file.relative_to(ws.RUST)).read_bytes()
    flags=f'-Ldependency={ws.OUT} '+binding(command,ws.OUT,ws.RUST)
    env={'CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS':flags,'RUSTDOCFLAGS':flags}
    cmd=['cargo','test','--offline','--locked','-p','exact-layout','--test','publication']
    debug=command(*cmd,cwd=work,env={**os.environ,**env,'CARGO_TARGET_DIR':str(ws.OUT/'target-adapted')})
    print(debug)
    assert '6 passed' in debug
    if debug_only: return
    results=[ws.suite(work,p,'--','--include-ignored',env=env) for p in ('exact-layout','exact-layout-grid')]
    return results+[dict(command=' '.join(cmd),passed=6,failed=0,ignored=0)]
