"""Run after check.sh using its release libraries and extracted Rust bodies."""
import os
from pathlib import Path
import subprocess
import shutil

oracle = Path(__file__).resolve().parent
built = Path(os.environ['CARGO_TARGET_DIR'])/'cli-analysis'
work = built/'cost'
(work/'abi').mkdir(parents=True,exist_ok=True)
shutil.copyfile(oracle/'cost.rs',work/'cost.rs')
shutil.copyfile(built/'original.rs',work/'original.rs')
rank = (Path(os.environ['RUST_TREE'])/'contract/lower/src/warning_rank.rs').read_text()
(work/'rank.rs').write_text(rank[rank.index('pub fn rank('):rank.index('/// A warning that is information')])
args = ['rustc','--edition=2024','-O','cost.rs','-Lnative=.']
for name in ('holes','entries','ranking','reply'):
    for file in ('abi/'+name+'.rs','lib'+name+'.a'):
        shutil.copyfile(built/file,work/file)
    args.append('-lstatic='+name)
subprocess.run(args,cwd=work,check=True)
subprocess.run(['./cost'],cwd=work,check=True)
