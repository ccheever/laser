"""Benchmark the pinned Rust walk against the K runtime via actual OS calls."""
from pathlib import Path
import os,shutil,statistics,subprocess
repo=Path(__file__).resolve().parent
work=Path(os.environ['CARGO_TARGET_DIR'])/'cli-native/walk-bench'
work.mkdir(parents=True,exist_ok=True)
os.chdir(work)
shutil.copyfile(repo.parent/'walk.lsrk','walk.lsrk')
shutil.copyfile(repo.parents[1]/'vendor/base/text.lsrk','text.lsrk')
shutil.copytree(repo/'adapter','adapter',dirs_exist_ok=True)
original=(Path(os.environ['RUST_TREE'])/'contract/cli/src/native.rs').read_text()
start=original.index('pub fn app_text(')
body=original[start:original.index('\n}',start)+2]
Path('measure.rs').write_text((repo/'walk_bench.rs').read_text().replace('// REFERENCE',body))
subprocess.run([os.environ['LASER'],'build','walk.lsrk','--release','--lean',
                '--emit-abi','abi','--static-lib','libwalk.a'],check=True)
subprocess.run(['rustc','--edition=2024','-O','measure.rs','-Lnative=.','-lstatic=walk'],check=True)
data=subprocess.check_output(['./measure'],text=True)
Path('raw.ns').write_text(data)
samples=[list(map(int,row.split())) for row in data.splitlines()]
assert len(samples)==15
print(data)
for j in [1,2]:print(statistics.quantiles([r[j]/r[0] for r in samples],n=4))
