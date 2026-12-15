import os,subprocess
from pathlib import Path
d=Path(os.environ['TMPDIR'])
def run(*cmd):
    subprocess.run(cmd,cwd=d/'stock',check=True)
run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name=ca_ffi',d/'abi/ca.rs','-L',d,'-lstatic=ca','-o',d/'libca_ffi.rlib')
run('cargo','rustc','--offline','--locked','--release','-p','ca-oracle','--','--cfg','ca_bench','--extern','ca_ffi='+str(d/'libca_ffi.rlib'),'-L',d)
import sys
binary=Path(os.environ['CARGO_TARGET_DIR'])/'release/ca-oracle'
print('page-clock check_all, prepared inputs')
print('pair implementation repetitions input_bytes elapsed_ns max_rss_bytes')
for i in range(9):
    for language in (['Rust','K'] if i%2==0 else ['K','Rust']):
        with (d/'sample.txt').open('w+') as output:
            child = subprocess.Popen([binary,language],cwd=d/'stock',stdout=output)
            _, status, usage = os.wait4(child.pid, 0)
            child.returncode = os.waitstatus_to_exitcode(status)
            if child.returncode:
                raise SystemExit(child.returncode)
            peak = usage.ru_maxrss * (1024 if sys.platform.startswith('linux') else 1)
            output.seek(0)
            print(i,output.read().strip(),peak,flush=True)
