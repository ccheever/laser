"""Inject faults into the comparison harness only, after the ABI returns."""
import os
import re
import subprocess as sp
from replies import proxy

def instrument(build, count):
    main=build/'main.rs'
    main.write_text(proxy(main.read_text(),(build/'abi'/(build.name+'.rs')).read_text()))
    hits=0
    for p in [main,build/'adapted.rs',build/'dt_directory.rs']:
        if not p.exists():continue
        body=p.read_text()
        body,n=re.subn(r'if (crate::SKIP.get\(\)==Some\(&[0-9]+\)|std::env::args\(\).nth\(2\).is_some\(\))',
                       r'let (_scope,early)=crate::dt_scope(\1);if early',body)
        hits+=n
        # The batch worker borrows its parent's injection flag across
        # the scoped thread boundary. Other tests stay thread-local.
        if p.stem=='adapted' and 'scope.spawn(|| loop {' in body:
            body=body.replace('std::thread::scope(|scope|{',
                      'let alter_worker=crate::DT_ACTIVE.get();std::thread::scope(|scope|{')
            body=body.replace('scope.spawn(|| loop {',
                      'scope.spawn(|| loop { crate::DT_ACTIVE.set(alter_worker);')
        p.write_text(body)
    assert hits==count
    from stock import inject
    inject(build, count)

def refused(fault,entry,build):
    assert fault.returncode and b'panicked' in fault.stderr,entry
    trial=sp.run(fault.args,cwd=build,capture_output=True,timeout=60,
                 env={**os.environ,'DT_ALTER_REPLY':'1','DIFFTEST_JOBS':'2'})
    mismatch=any(marker in trial.stderr for marker in
                 (b'assertion',b'verdict mismatch',b'every batch prepared'))
    assert trial.returncode and b'changed dt_' in trial.stderr and mismatch, (entry,trial.stderr[:400])

    # With the same poisoned entry, substitute the stock result after K.
    # Losing the mismatch is exactly what the check above rejects.
    restored=sp.run(fault.args,cwd=build,capture_output=True,timeout=90,
                    env={**os.environ,'DT_ALTER_REPLY':'1','DT_RESTORE':'1','DIFFTEST_JOBS':'2'})
    if restored.returncode or b'changed dt_' not in restored.stderr or b'restored stock' not in restored.stderr:
        raise RuntimeError((entry,restored.returncode,restored.stderr[:250],restored.stderr[-450:]))
