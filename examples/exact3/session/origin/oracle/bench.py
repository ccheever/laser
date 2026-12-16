import shutil,subprocess
from pathlib import Path

def measure(work,run):
    s=Path('oracle/observe.rs').read_text()
    (work/'evaluate.rs').write_text(s[s.index('fn evaluate'):s.index('fn main')])
    shutil.copy('oracle/bench.rs',work)
    run('rustc','--edition=2021','-Awarnings','-O','bench.rs','-L.','-lstatic=origin')
    text='sample,k_first,rust_ns,k_ns,clean\n'+run('./bench')
    print(text)
    Path('bench.csv').write_text(text)
    bench=Path('oracle/bench.rs').read_text()
    (work/'memory.rs').write_text(bench.split('fn main()')[0]+Path('oracle/memory.rs').read_text())
    run('rustc','--edition=2021','-Awarnings','-O','memory.rs','-L.','-lstatic=origin')
    mem='k,calls,bytes,clean\n'+run('./memory')
    print(mem)
    Path('memory.csv').write_text(mem)
