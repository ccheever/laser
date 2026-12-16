import json
import os
import random
import shutil
import statistics
import subprocess
import sys
from group_runner import evidence, oracle, run, rustc, work


def rss(label, arm):
    child = subprocess.Popen(['./bench',label,arm],cwd=work)
    _, status, usage = os.wait4(child.pid, 0)
    child.returncode = os.waitstatus_to_exitcode(status)
    assert child.returncode == 0
    return usage.ru_maxrss * (1 if sys.platform == 'darwin' else 1024)


def measure():
    run(2,'prepare',['python3',oracle/'prepare.py'])
    shutil.copyfile(oracle/'adapter/build.rs',work/'build.rs')
    shutil.copyfile(oracle/'bench.rs',work/'bench.rs')
    rustc('bench','bench','-L','native=.','-l','static=agent_manifest','-l','static=routes',
          '-l','static=web','-l','static=mcp','-l','static=faces',deps=('serde_json','exact_plan'))
    lines=run(2,'notes',['./bench'])
    print('workload\tpair\trepetitions\trust_ns\tk_ns\trust_control_ns')
    print(lines,end='')
    results={}
    for row in lines.splitlines():
        label,*fields=row.split('\t')
        results.setdefault(label,{'pairs':[]})['pairs'].append(list(map(int,fields)))
    assert set(results)=={'face','manifest','web','integrated'}
    rng=random.Random(1213001)
    median=statistics.median
    for label,data in results.items():
        rows=data['pairs']
        assert [row[0] for row in rows]==list(range(21))
        differences=[100*(k/r-1) for _,_,r,k,_ in rows]
        resampled=sorted(median(rng.choices(differences,k=len(rows))) for _ in range(10000))
        data.update(median_rust_ns=median(r/n for _,n,r,_,_ in rows),
                    median_k_ns=median(k/n for _,n,_,k,_ in rows),
                    median_change_pct=median(differences),
                    interval_pct=[resampled[249],resampled[9749]],
                    median_absolute_control_pct=median(abs(100*(c/r-1)) for _,_,r,_,c in rows),
                    peak_rss_bytes={arm:[rss(label,arm) for _ in range(3)] for arm in ('rust','k')})
        print(label,{k:v for k,v in data.items() if k!='pairs'})
    evidence.update(workloads=results,columns='pair repetitions rust_ns k_ns rust_control_ns',
                    peak_rss_command='./bench WORKLOAD ARM')
    (work/'benchmark.json').write_text(json.dumps(evidence,indent=2)+'\n')
