"""Test a kmutate copy against the committed vectors, without Rust sources."""
from pathlib import Path
import gzip, hashlib, subprocess, os, sys
from join import library, src
work=Path(os.environ['TERM_MUTATION_WORK'])
code=(work/'prefix').read_text()+library(True)
name=hashlib.sha256(code.encode()).hexdigest()
dest=work/name
dest.mkdir(exist_ok=True)
(dest/'plans.txt').write_bytes(gzip.decompress((src/'oracle/plans.gz').read_bytes()))
(dest/'term.lsrk').write_text(code)
if not (dest/'term.wasm').exists():
    with (dest/'build.log').open('w') as log:
        subprocess.run([os.environ['LASER'],'build','term.lsrk','--release','--lean','--target=wasm32',
            '--wasm-export','laser_cl_termination_check','--wasm-export','laser_cl_termination_check_warnings',
            '--wasm-export','laser_cl_termination_site_bound_holds_for_all_admitted_values'],stdout=log,stderr=subprocess.STDOUT,check=True,cwd=dest)
with (dest/'result.log').open('w') as log:
    sys.exit(subprocess.call(['node',src/'oracle/wasm.js','term.wasm',src/'oracle/limits.txt'],cwd=dest,stdout=log,stderr=subprocess.STDOUT))
