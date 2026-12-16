from pathlib import Path
import os, shutil, subprocess, sys

def bench(run,folder,tree):
    main=(tree/'loop/src/main.rs').read_text()
    (folder/'stock.rs').write_text(main[main.index('fn largest_unit_costs'):main.index('#[cfg(test)]')].replace('fn largest_unit_costs','fn stock_rank'))
    for src in ['oracle/adapter/rank.rs','oracle/bench.rs']:
        shutil.copy(src,folder)
    run(['rustc','--edition=2021','-O','bench.rs','-L','.','-lstatic=cli'],folder)
    data=run(['./bench','both'],folder)
    for mode in ('rust','k'):
        line=subprocess.check_output([sys.executable,'-c',
            "import resource,subprocess;subprocess.check_output(['./bench','"+mode+"']);print(resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)"],cwd=folder,text=True)
        data+=f'# {mode} ru_maxrss {line}'
    print(data)
    Path('oracle/bench.csv').write_text(data)
