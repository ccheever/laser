import os, statistics, platform
from stage import lower, work, overlay, oracle

def bench(run):
    os.environ['DESIGN_LIB']=str(work)
    source=(oracle/'bench.rs').read_text()
    (lower/'examples/design_bench.rs').write_text(source)
    run('bench_build',['cargo','rustc','--offline','--locked','--release','-p','contract-lower','--example','design_bench','--','-Lnative='+str(work),'-lstatic=design'],overlay)
    samples=run('bench',[work.parent/'release/examples/design_bench'])
    print('pair,rust_ns,k_ns,control_ns\n'+samples)
    path=work/'bench.csv'
    path.write_text('pair,rust_ns,k_ns,control_ns\n'+samples)
    ratio=[int(k)/int(r) for _,r,k,_ in (line.split(',') for line in samples.splitlines())]
    for which in ('K','Rust'):
        opt='-l' if platform.system()=='Darwin' else '-v'
        print(run('memory_'+which,['/usr/bin/time',opt,work.parent/'release/examples/design_bench',which]))
    print('ratio median/min/max',statistics.median(ratio),min(ratio),max(ratio))
