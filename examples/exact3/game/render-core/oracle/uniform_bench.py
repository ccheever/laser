"""Rotate the original callback, K writer and checked Rust slice implementation."""
import csv, os, random, statistics, subprocess, sys
from pathlib import Path
work=Path(sys.argv[1]).resolve()
rust=Path(os.environ['RUST_TREE'])
source=(rust/'game/render-core/src/time.rs').read_text()
stock=source[source.index('use crate::'):].replace('use exact_game_core::Tick;', 'use crate::Tick;')
(work/'stock_time.rs').write_text(stock)
tail=stock[stock.index('                let displayed ='):stock.index('                gpu.globals(')]
(work/'tail.rs').write_text('{\n'+tail+'}\n')
subprocess.run(['rustc','--edition=2021','--cfg','exact_baked_shaders','-O','-C','codegen-units=1',
    Path(__file__).with_suffix('.rs').resolve(),'-Lnative='+str(work),'-lstatic=joined','-o',work/'uniform-bench'],
    check=True,cwd=rust/'game',env=dict(os.environ,OUT_DIR=str(work)))
output=subprocess.check_output([work/'uniform-bench'],text=True)
(work/'uniform.csv').write_text(output)
print(output,end='')
samples=list(csv.DictReader(output.splitlines()))
assert len(samples)==21
for control in ['stock_ns','equivalent_ns']:
    rng=random.Random(412)
    ratios=[100*(int(r['k_ns'])/int(r[control])-1) for r in samples]
    means=sorted(statistics.median(rng.choices(ratios,k=len(ratios))) for _ in range(10000))
    print(control,statistics.median(ratios),means[250],means[9750])
