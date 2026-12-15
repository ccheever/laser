"""Alternate fresh optimized processes. RSS includes teardown and the runtime."""
import json
import os
from pathlib import Path
import shutil
import statistics
import sys

from adapter.install import install, restore


def sample(binary, output):
    with output.open('wb') as dst:
        pid = os.fork()
        if pid == 0:
            os.dup2(dst.fileno(), 1)
            os.execl(str(binary), str(binary))
        _, status, usage = os.wait4(pid, 0)
    assert status == 0
    ns, total = map(int, output.read_text().split())
    return dict(ns=ns, checksum=total,
                peak_rss_bytes=usage.ru_maxrss * (1 if sys.platform == 'darwin' else 1024))


def bench(tree, work, rust, run):
    worker = tree / 'engine/worker'
    src = worker / 'src/bin'
    src.mkdir(exist_ok=True)
    shutil.copy2(worker/'examples/probe.inc', src)
    (src/'burst.rs').write_text(Path('oracle/capacity.rs').read_text().split('fn main()')[0]
                                + Path('oracle/bench.rs').read_text())
    try:
        for arm in ('rust', 'k'):
            if arm == 'k':
                install(tree, work, rust)
            messages=run('cargo','build','--offline','--locked','--release','-p','exact-engine-worker',
                '--bin','burst','--message-format=json',cwd=tree)
            binary=next(item['executable'] for item in map(json.loads,messages.splitlines())
                        if item.get('executable') and item['target']['name']=='burst')
            shutil.copy2(binary, work/arm)
    finally:
        (src/'burst.rs').unlink(missing_ok=True)
        (src/'probe.inc').unlink(missing_ok=True)
        restore(tree, rust)
    pairs = []
    for i in range(12):
        order = ['rust','k'] if i%2==0 else ['k','rust']
        pair = {arm:sample(work/arm,work/'sample') for arm in order}
        assert pair['rust']['checksum']==pair['k']['checksum']
        print(json.dumps(pair),flush=True)
        pairs.append(pair)
    result = dict(workload='65536 press admissions and one QueueFull',pairs=pairs)
    for arm in ('rust','k'):
        result[arm] = {key:statistics.median(p[arm][key] for p in pairs)
                       for key in ('ns','peak_rss_bytes')}
    print(result['rust'],result['k'])
    (work/'bench.json').write_text(json.dumps(result,indent=2)+'\n')
