import csv, json, re, sys
from pathlib import Path

def benchmark(run, flags, root, rust, abi, work):
    library = work/'libgd_native.rlib'
    run('rustc','--edition=2021','-O','-Cpanic=abort','--crate-type=rlib','--crate-name=gd_native',
        abi/'names.rs','-Lnative='+str(abi),'-lstatic=gd','-o',library,cwd=rust)
    exe=work/'bench'
    run('rustc',root/'oracle/bench.rs',*flags,'--extern=gd_native='+str(library),'-o',exe,cwd=rust)
    for mode in ("repeat-template","block"):
        measure(run,exe,mode)

def measure(run,exe,mode):
    data=run(exe,mode)
    print(data,end='')
    rows=list(csv.DictReader(data.splitlines()))
    summary=dict(workload=mode,pairs=len(rows))
    for arm in ('k','rust_control'):
        ratios=sorted(100*(int(r[arm+'_ns'])/int(r['rust_ns'])-1) for r in rows)
        summary[arm+'_change_percent']=[round(ratios[i],2) for i in (3,7,11)]
    for arm in ('rust','k'):
        rss=[]
        for _ in range(3):
            args = ['-l'] if sys.platform == 'darwin' else ['-f', '%M maximum resident set size']
            result=run('time', *args,exe,mode,arm)
            assert rows[0]['checksum'] in result
            rss.append(int(re.search(r'(\d+)\s+maximum resident set size',result)[1]) * (1 if sys.platform == 'darwin' else 1024))
        summary[arm+'_rss_bytes']=rss
    print(summary)
    Path('oracle/'+mode+'.csv').write_text(data)
    Path('oracle/'+mode+'.json').write_text(json.dumps(summary,indent=2)+'\n')
