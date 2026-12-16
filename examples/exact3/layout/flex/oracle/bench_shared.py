"""Time the shared interfaces in the same binding as the last group."""
import csv
from pathlib import Path
import sys
from workspace import OUT, HERE, RUST, run, rust_flags
from adapter.integrate import binding

sys.path.insert(0, str(HERE / 'frame/oracle'))
from check import library

def main():
    name = 'shared-bench'
    root = OUT / name
    library(name)
    flags = binding(root, source=root)
    pending = Path('layout/oracle/adapter/order_adapter.rs').read_text()
    factory = Path('frame/oracle/adapter/driver.rs').read_text()
    source = Path('oracle/bench_shared.rs').read_text()
    source += '\n' + pending[pending.index('fn pending_words('):]
    source += '\n' + factory[factory.index('fn f_children('):]
    (root / 'main.rs').write_text(source)
    run('rustc', *rust_flags(), *flags.split(), root/'main.rs', '-o', root/'bench', cwd=RUST)
    output = run(root/'bench', cwd=root).stdout
    print(output)
    data = output[output.index('workload,pair,'):]
    rows = list(csv.DictReader(data.splitlines()))
    for name in ('pending', 'children'):
        assert [int(r['pair']) for r in rows if r['workload']==name] == list(range(20))
    (root/'shared.csv').write_text(data)

if __name__=='__main__':
    main()
