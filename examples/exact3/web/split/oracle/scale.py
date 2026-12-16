"""Paired optimized descending-key census benchmark. No target layout assumptions."""
import os,json,subprocess,sys
from pathlib import Path

def measure(work,ev):
    cmd=['cargo','build','--offline','--locked','--release','--message-format=json',
         '--manifest-path','oracle/scale/Cargo.toml','--target-dir',str(work/'scale-target')]
    env=dict(os.environ,BINDINGS=str(work/'websplit.rs'),RUSTFLAGS=f'-L native={work} -lstatic=websplit')
    log=subprocess.check_output(cmd,env=env,text=True)
    exe,=[m['executable'] for m in map(json.loads,log.splitlines()) if m.get('executable')]
    with (work/'scale-samples').open('w') as out:
        proc=subprocess.Popen([exe],stdout=out)
        _,status,rss=os.wait4(proc.pid,0)
        proc.returncode=os.waitstatus_to_exitcode(status)
        assert not proc.returncode
    rows=(work/'scale-samples').read_text().splitlines()
    assert len(rows)==15
    result={k:ev[k] for k in ('rustc','compiler_pin','rust_pin','host')}
    result.update(workload='descending census',rows=rows,
                  columns=['routes','bytes','rust_ns','k_ns'],
                  peak_rss_bytes=rss.ru_maxrss*(1 if sys.platform=='darwin' else 1024))
    print(result)
    return result
