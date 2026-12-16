import statistics
import subprocess
from group import *
from source import *


def bench(code):
    path=OUT/'captures.lsrk'
    path.write_text(code)
    native(path)
    exe=compile_oracle('captures_bench','mod adapter {'+support()+read('adapter')+'}\n'+read('bench'),libraries=['captures'])
    rows=[]
    for i in range(9):
        pair={}
        modes=['rust','control','k']
        for mode in (modes if i%2==0 else reversed(modes)):
            p=subprocess.Popen([exe,mode],stdout=subprocess.PIPE)
            _,status,usage=os.wait4(p.pid,0)
            p.returncode=os.waitstatus_to_exitcode(status)
            assert p.returncode==0
            ns,octets=map(int,p.stdout.read().split())
            pair[mode]=dict(ns=ns,bytes=octets,rss_bytes=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024))
        assert len({v['bytes'] for v in pair.values()})==1
        print(pair,flush=True)
        rows.append(pair)
    stats={}
    for mode in modes:
        stats[mode]={k:statistics.median(p[mode][k] for p in rows) for k in ('ns','rss_bytes')}
        ratios=sorted(p[mode]['ns']/p['rust']['ns'] for p in rows)
        stats[mode]['ratio_ranks_2_5_8']=[ratios[i] for i in (1,4,7)]
    print(stats)
    result=dict(workload='64 box parse and render with ports, lines and empty pieces',iterations=2000,warmup=100,
                compiler=os.environ['K_PIN'],rust=os.environ['EXACT3_PIN'],host=platform.platform(),
                rustc=run('rustc','--version').decode().strip(),samples=rows,summary=stats)
    Path('captures/bench.json').write_text(json.dumps(result,indent=2)+'\n')
