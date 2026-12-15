import json
import os
from pathlib import Path
import platform
import shutil
import statistics
import subprocess

from trace import join


def bench(work,rust,laser):
    src=work/'idx.lsrk'
    src.write_text(join()+Path('index/owner.lsrk').read_text())
    abi=work/'abi'
    subprocess.run([laser,'build',src,'--release','--lean','--owner','CpSizeIndex',
                    '--emit-abi',abi,'--static-lib',abi/'libcpindex.a'],check=True)
    subprocess.run(['rustc','--edition=2024','-Copt-level=3',Path('oracle/bench.rs').resolve(),
                    '-L',abi,'-lstatic=cpindex','-o',work/'bench'],cwd=rust,
                   env={**os.environ,'OUT_DIR':str(abi)},check=True)
    def sample(arm):
        cmd=[work/'bench',arm]
        use_time=Path('/usr/bin/time').exists() and platform.system()=='Linux'
        if use_time:
            cmd=['/usr/bin/time','-o',work/'rss','-f','%M',*cmd]
        ns,check=map(int,subprocess.check_output(cmd,text=True).split())
        return dict(ns=ns,checksum=check,peak_kib=int((work/'rss').read_text()) if use_time else None)
    pairs=[]
    for i in range(10):
        order=['rust','k'] if i%2==0 else ['k','rust']
        row={arm:sample(arm) for arm in order}
        if row['rust']['checksum']!=row['k']['checksum']:
            raise ValueError(row)
        if i:
            pairs.append(row)
            print(i,row,flush=True)
    compare=[r['k']['ns']/r['rust']['ns'] for r in pairs]
    result=dict(workload='prefix',rows=16384,queries=200000,host=platform.platform(),
                compiler_sha256=__import__('hashlib').sha256(Path(laser).read_bytes()).hexdigest(),
                pairs=pairs,median_ratio=statistics.median(compare),quartiles=statistics.quantiles(compare))
    Path('baseline.json').write_text(json.dumps(result,indent=2)+'\n')
    print('Median K/Rust',result['median_ratio'])
    shutil.rmtree(work)
