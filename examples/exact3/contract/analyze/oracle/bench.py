import os,subprocess
from pathlib import Path
d=Path(os.environ['TMPDIR'])
def run(*cmd):
    subprocess.run(cmd,cwd=d/'stock',check=True)
run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name=ca_ffi',d/'abi/ca.rs','-L',d,'-lstatic=ca','-o',d/'libca_ffi.rlib')
run('cargo','rustc','--offline','--locked','--release','-p','ca-oracle','--','--cfg','ca_bench','--extern','ca_ffi='+str(d/'libca_ffi.rlib'),'-L',d)
import re
binary=Path(os.environ['CARGO_TARGET_DIR'])/'release/ca-oracle'
print('page-clock check_all, prepared inputs')
print('pair implementation repetitions input_bytes elapsed_ns max_rss_bytes')
for i in range(9):
    for language in (['Rust','K'] if i%2==0 else ['K','Rust']):
        trial=subprocess.run(['/usr/bin/time','-l',binary,language],cwd=d/'stock',capture_output=True,text=True)
        if trial.returncode:
            print(trial.stderr)
            trial.check_returncode()
        peak=re.search(r'(\d+)\s+maximum resident set size',trial.stderr)[1]
        print(i,trial.stdout.strip(),peak,flush=True)
