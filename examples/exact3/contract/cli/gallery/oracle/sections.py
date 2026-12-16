"""Compare the remaining section workloads on the staged libraries."""
import shutil
from group_runner import work, oracle, run, rustc


def measure():
    shutil.copyfile(oracle/'sections.rs',work/'sections.rs')
    rustc('sections','sections','-Lnative=.','-lstatic=gallery','-lstatic=placement','-lstatic=catalog','-lstatic=generate')
    print(run(2,'bench_sections',['./sections']))
