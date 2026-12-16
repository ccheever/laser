"""Test a kmutate copy against the committed vectors without Rust sources."""
from pathlib import Path
import gzip, hashlib, subprocess, os, sys
from join import library, src

work = Path(os.environ['TERM_MUTATION_WORK'])
code = (work/'prefix').read_text()+library(True)
# Entry points wasm.js calls. A change of list builds a fresh module.
EXPORTS = ('check','check_warnings','plan_warnings','plan_warnings_mapped','append_warnings','warning_id','site_bound_holds_for_all_admitted_values','emit')
dest = work/hashlib.sha256((code+repr(EXPORTS)).encode()).hexdigest()
dest.mkdir(exist_ok=True)
(work/'last').write_text(dest.name)
for name in ('plans','generated'):
    (dest/(name+'.txt')).write_bytes(gzip.decompress((src/'oracle'/(name+'.gz')).read_bytes()))
(dest/'term.lsrk').write_text(code)
laser = os.environ['LASER']
if not (dest/'term.wasm').exists():
    with (dest/'build.log').open('w') as log:
        subprocess.run([laser,'build','term.lsrk','--release','--lean','--target=wasm32',
            *[x for name in EXPORTS for x in ('--wasm-export','laser_cl_termination_'+name)]],
            stdout=log,stderr=subprocess.STDOUT,check=True,cwd=dest)
with (dest/'result.log').open('w') as log:
    # Node 26 can hang shutting down after an assertion during tier-up.
    # Keep all vector assertions and require a normal exit from the runner.
    result = subprocess.call(['node','--no-wasm-tier-up',src/'oracle/wasm.js','term.wasm',src/'oracle/limits.txt',
                              'plans.txt','generated.txt'],
                             cwd=dest,stdout=log,stderr=subprocess.STDOUT)
(dest/'node-status').write_text(str(result))
if result:
    sys.exit(result)
tests = code+(src/'oracle/private.lsrk').read_text()
stamp = dest/hashlib.sha256(tests.encode()).hexdigest()
if not stamp.exists():
    (dest/'private.lsrk').write_text(tests)
    with (dest/'private.log').open('w') as log:
        subprocess.run([laser,'test','private.lsrk'],stdout=log,stderr=subprocess.STDOUT,check=True,cwd=dest)
    stamp.touch()
