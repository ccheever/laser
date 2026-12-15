import json
import os
import platform
import statistics
import subprocess
import sys
from pathlib import Path


def measure(run, src, out):
    exe = out/'bench'
    run('rustc','--edition=2021','-O','oracle/bench.rs','-L',f'native={out}',
        '-l','static=corpus','-o',exe,env={'LC_GEOMETRY':str(src/'geometry.rs'),
                                            'LC_BINDING':str(out/'corpus.rs')})
    result={'workload':'64 equal boxes with ports and two text rectangles, already in each native layout',
            'warmup':1000,'iterations':12000,'host':platform.platform(),
            'compiler_pin':os.environ['K_PIN'],'rust_pin':os.environ['EXACT3_PIN'],
            'rustc':run('rustc','--version').decode().strip(),
            'load':run('uptime').decode().strip(),'pairs':[]}
    modes=['rust','k','control','adapter']
    result['timing_rule']='Nine alternating blocks, medians, and second through eighth paired ratios. Control repeats the exact Rust path. Adapter packs both tapes on each call.'
    for i in range(9):
        pair={}
        for mode in (modes if i%2==0 else reversed(modes)):
            p=subprocess.Popen([exe,mode],stdout=subprocess.PIPE)
            _,status,usage=os.wait4(p.pid,0)
            p.returncode=os.waitstatus_to_exitcode(status)
            assert p.returncode==0
            ns,checksum=map(int,p.stdout.read().split())
            assert checksum==result['iterations']
            rss=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024)
            pair[mode]={'ns':ns,'peak_rss_bytes':rss,'checksum':checksum}
        print(pair)
        result['pairs'].append(pair)
    for mode in modes:
        result[mode]={k:statistics.median(p[mode][k] for p in result['pairs']) for k in ('ns','peak_rss_bytes')}
        ratios=sorted(p[mode]['ns']/p['rust']['ns'] for p in result['pairs'])
        # For nine independent pairs the [2nd, 8th] order statistics give
        # 96.1% nominal coverage for the population median. Machine load
        # can correlate samples, so report ranks without claiming coverage.
        result[mode]['paired_ratio_ranks_2_5_8']=[ratios[i] for i in (1,4,7)]
        print(mode,result[mode])
    Path('bench.json').write_text(json.dumps(result,indent=2)+'\n')
