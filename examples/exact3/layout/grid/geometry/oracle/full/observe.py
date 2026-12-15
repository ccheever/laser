"""Reject each adapter shortcut even when every answer is correct."""
import json
import os
from pathlib import Path
import re

def check(run, dst, work, groups):
    grid=dst/'layout/grid'
    full=Path('oracle/full')
    with (grid/'bindings/lib.rs').open('a') as f:
        print((full/'observe.rs').read_text(),file=f)
    fixtures=(full/'fixtures.rs').read_text()
    calls=re.findall(r'#\[test\]\s*fn (gd_\w+)\(\)',fixtures)
    assert calls
    mask=sum(1<<tag for tag in groups)
    exercise='\n'.join(f'    {name}();' for name in calls)
    (grid/'src/fixtures.rs').write_text(fixtures+f'''
#[test]
fn gd_observed() {{
{exercise}
    let seen=gd_native::ENTERED.load(core::sync::atomic::Ordering::Relaxed);
    assert_eq!(seen, {mask}, "missing native geometry call mask {{}}", seen ^ {mask});
}}
''')
    (grid/'src/capture.rs').write_text((full/'capture.rs').read_text())
    with (grid/'src/lib.rs').open('a') as f:
        print('\n#[cfg(test)] mod capture; #[cfg(test)] mod fixtures;',file=f)
    log=run('cargo','test','--offline','--locked','--target-dir',work/'integrated-target','-p','exact-layout-grid','--lib',
            '--no-run','--message-format=json',cwd=dst)
    artifacts=[json.loads(line) for line in log.splitlines() if line.startswith('{')]
    exe,=[x['executable'] for x in artifacts if x.get('executable') and x['profile']['test']]
    refused=[]
    for tag in [0,*groups]:
        env=dict(os.environ,GD_SKIP=str(tag),GD_VECTORS=str(work/'vectors.bin'))
        log=run(exe,'--exact','fixtures::gd_observed',cwd=dst,env=env,reject=tag!=0)
        if tag==0:
            assert 'fixtures::gd_observed ... ok' in log, log
        else:
            assert f'missing native geometry call mask {1<<tag}\n' in log, log
            refused.append(tag)
    print("Correct answers with skipped K calls rejected",refused,flush=True)
    return refused
