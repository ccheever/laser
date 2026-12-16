import json, platform, resource, shutil, statistics, subprocess
from pathlib import Path

def bench(work,rust,run):
    for f in [Path('oracle/bench.rs'),Path('oracle/adapter/pack.rs'),rust/'contract/cli/src/symbols/elements.rs',work/'abi/symbols.rs']:
        shutil.copyfile(f,work/f.name)
    run(2,['rustc','@libs.args','bench.rs','-L','native=.','-lstatic=symbols','-o','bench'])
    pairs=[{} for i in range(15)]
    for line in run(2,['./bench']).splitlines():
        print(line)
        i,j,t,p,n=map(int,line.split(','))
        pairs[i][j]=t
    ratios={}
    memory=[]
    for j in range(4):
        changes=sorted(100*(row[j]/row[0]-1) for row in pairs)
        ratios[j]=[round(x,2) for x in [changes[3],statistics.median(changes),changes[-4]]]
        # Start a separate process per mode. Each performs the same warmup comparison.
        proc=subprocess.Popen(['./bench',str(j)],cwd=work,stdout=subprocess.DEVNULL)
        _,rc,stats=__import__('os').wait4(proc.pid,0)
        proc.returncode=rc
        assert rc==0
        memory.append(stats.ru_maxrss)
    data=dict(workload='32 authored input elements x 100',packet_bytes=p,result_bytes=n,
              modes=['shipping','K prepacked','K including packing','shipping repeat'],
              paired_ns=pairs,percent_change_low_median_high=ratios,
              process_maxrss=memory,maxrss_units='bytes' if platform.system()=='Darwin' else 'KiB')
    print(ratios,memory)
    Path('bench.json').write_text(json.dumps(data,indent=2)+'\n')
