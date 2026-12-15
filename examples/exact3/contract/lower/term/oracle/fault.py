"""Test a kmutate copy against the committed vectors without Rust sources."""
from pathlib import Path
import gzip, hashlib, subprocess, os, sys
from join import library, src

work = Path(os.environ['TERM_MUTATION_WORK'])
code = (work/'prefix').read_text()+library(True)
dest = work/hashlib.sha256(code.encode()).hexdigest()
dest.mkdir(exist_ok=True)
(work/'last').write_text(dest.name)
(dest/'plans.txt').write_bytes(gzip.decompress((src/'oracle/plans.gz').read_bytes()))
(dest/'term.lsrk').write_text(code)
laser = os.environ['LASER']
if not (dest/'term.wasm').exists():
    with (dest/'build.log').open('w') as log:
        subprocess.run([laser,'build','term.lsrk','--release','--lean','--target=wasm32',
            '--wasm-export','laser_cl_termination_check','--wasm-export','laser_cl_termination_check_warnings',
            '--wasm-export','laser_cl_termination_site_bound_holds_for_all_admitted_values'],
            stdout=log,stderr=subprocess.STDOUT,check=True,cwd=dest)
with (dest/'result.log').open('w') as log:
    result = subprocess.call(['node',src/'oracle/wasm.js','term.wasm',src/'oracle/limits.txt'],
                             cwd=dest,stdout=log,stderr=subprocess.STDOUT)
if result:
    sys.exit(result)
tests = code+(src/'oracle/private.lsrk').read_text()
stamp = dest/hashlib.sha256(tests.encode()).hexdigest()
if not stamp.exists():
    (dest/'private.lsrk').write_text(tests)
    with (dest/'private.log').open('w') as log:
        subprocess.run([laser,'test','private.lsrk'],stdout=log,stderr=subprocess.STDOUT,check=True,cwd=dest)
    stamp.touch()
