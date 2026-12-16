"""Paired optimized calls through the same public Rust interface."""
import json
import os
from pathlib import Path
import re
from statistics import median
import sys


def bench(rust,work,run,build,package,overlay,driver):
    driver.phase='bench'
    result=driver.report
    result.update(command='./check.sh bench',rustc=run('rustc','--version').strip(),
                  workload='65,536 conditional writes and readbacks over 1,024 captured rows',
                  rule='One warmup, alternate first, median paired K / stock - 1. Stock repeat for noise.',
                  columns=['rust_ns','k_ns','rust_repeat_ns','checksum'],samples=[],peak_rss_bytes={})
    code=build()
    owner=work/'holds.lsrk'
    owner.write_text(driver.join(['types.lsrk','holds/stack.lsrk','holds/owner.lsrk']))
    run(driver.laser,'build',owner,'--owner','GsHolds','--release','--lean','--emit-abi',
        work/'loans','--static-lib',work/'libholds.a')
    result['source_sha256']=driver.digest(code+owner.read_text())
    game,_=overlay['install'](rust,work)
    binaries={}
    for name,tree in [('rust',rust),('k',game.parent)]:
        folder=package(tree,work/('bench-'+name))
        out=folder/'target'
        run('cargo','build','--locked','--offline','--release','--bin','bench','--target-dir',out,cwd=folder)
        exe=binaries[name]=out/'release/bench'
        if sys.platform=='darwin':
            raw=run('/usr/bin/time','-l',exe)
            rss=int(re.search(r'(\d+)\s+maximum resident set size',raw)[1])
        else:
            raw=run('/usr/bin/time','-f','peak_kib=%M',exe)
            rss=int(re.search(r'peak_kib=(\d+)',raw)[1])*1024
        result['peak_rss_bytes'][name]=rss
    print(','.join(result['columns']))
    for i in range(11):
        batch={}
        for name in (['k','rust','repeat'] if i%2==0 else ['rust','k','repeat']):
            batch[name]=list(map(int,run(binaries.get(name,binaries['rust'])).strip().split(',')))
        assert len({row[1] for row in batch.values()})==1
        sample=[batch[name][0] for name in ('rust','k','repeat')]+[batch['rust'][1]]
        result['samples'].append(sample)
        print(*sample,sep=',',flush=True)
    for col,key in [(1,'paired_percent'),(2,'repeat_percent')]:
        result[key]=round(100*median(row[col]/row[0]-1 for row in result['samples']),2)
    print(result['paired_percent'],result['repeat_percent'],result['peak_rss_bytes'])
    result['commands']=driver.steps
    Path('holds/bench.json').write_text(json.dumps(result,indent=2)+'\n')
