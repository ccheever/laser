from pathlib import Path as P
import os,subprocess,shutil
out=P(os.environ['CARGO_TARGET_DIR'])/'port-guide'
source=P(os.environ['RUST_TREE'])/'game/guide'
stage=out/'walk'
(stage/'tests').mkdir(parents=True,exist_ok=True)
shutil.copytree(source/'src',stage/'src',dirs_exist_ok=True)
probe=stage/'tests/source_cap.rs'
probe.write_text((source/'tests/source_cap.rs').read_text()+'\n'+P('oracle/budget.rs').read_text())
os.environ['CARGO_MANIFEST_DIR']=str(source)
subprocess.run(['rustc','--edition=2021','--test',probe,'--extern','k='+str(out/'libk.rlib'),'-L','native='+str(out),'-o',stage/'walk'],check=True)
subprocess.run([stage/'walk','--test-threads=1'],check=True)
