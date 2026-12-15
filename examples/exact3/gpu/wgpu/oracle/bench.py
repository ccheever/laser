import json, os, platform, re, statistics, subprocess
from pathlib import Path

def baseline(gpu, src, run, cargo):
    import shutil
    shutil.copy('oracle/bench.rs',src)
    with (src/'lib.rs').open('a') as f:
        f.write('#[cfg(test)] mod bench;\n')
    result=run(*cargo,'--release','--lib','--no-run','--message-format=json',cwd=gpu)
    binary,=[obj['executable'] for line in result.splitlines() if line.startswith('{')
             for obj in [json.loads(line)] if obj.get('executable') and obj['target']['name']=='exact_gpu_wgpu']
    cmd=[binary,'bench::usage_baseline','--exact','--nocapture']
    result=run(*cmd,cwd=gpu)
    pairs=re.findall(r'PAIR (.+)',result)
    assert pairs
    csv='round,rust_ns,k_ns,checksum\n'+'\n'.join(pairs)+'\n'
    print(csv)
    Path('oracle/bench.csv').write_text(csv)
    data={'workload':'buffer_usage','masks':1000000,'host':platform.platform()}
    for arm,index in [('rust',1),('k',2)]:
        os.environ['WG_ARM']=arm
        darwin=platform.system()=='Darwin'
        out=run('/usr/bin/time','-l' if darwin else '-v',*cmd,cwd=gpu)
        match=re.search(r'(\d+)\s+maximum resident set size' if darwin else
                        r'Maximum resident set size \(kbytes\): (\d+)',out)
        assert match and 'bench::usage_baseline ... ok' in out
        data[arm]={'median_ns':statistics.median(int(p.split(',')[index]) for p in pairs),
                   'process_peak_bytes':int(match[1])*(1 if darwin else 1024)}
    print(data)
    Path('oracle/memory.json').write_text(json.dumps(data,indent=2)+'\n')
