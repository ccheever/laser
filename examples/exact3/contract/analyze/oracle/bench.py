import os,subprocess
from pathlib import Path
d=Path(os.environ['TMPDIR'])
def run(*cmd):
    subprocess.run(cmd,cwd=d/'stock',check=True)
run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name=ca_ffi',d/'abi/ca.rs','-L',d,'-lstatic=ca','-o',d/'libca_ffi.rlib')
run('cargo','rustc','--offline','--locked','--release','-p','ca-oracle','--','--cfg','ca_bench','--extern','ca_ffi='+str(d/'libca_ffi.rlib'),'-L',d)
run('/usr/bin/time','-l',Path(os.environ['CARGO_TARGET_DIR'])/'release/ca-oracle','bench')
