"""Additional controls for a completed check.sh overlay. Preserve nonzero exits."""
from pathlib import Path
from collections import Counter
import json
import os
import re
import subprocess
import sys

work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'cl_params'
overlay=work/'adapter-tree'
ffi=work/'libcl_ffi.rlib'
assert ffi.is_file() and (overlay/'Cargo.toml').is_file()
flags=f'-L dependency={work} --extern cl_ffi={ffi}'
env=dict(os.environ,RUSTFLAGS=flags,RUSTDOCFLAGS=flags,RUST_TEST_THREADS='2')
if 'LANE_ROOT' in env:
    env['TMPDIR']=str(Path(env['LANE_ROOT'])/'scratch')
filters=['forma_base_expression','forma_base_scale','forma_base_shadow',
         'forma_motion','forma_native_params','forma_package_params','forma_params',
         'forma_params_scope','forma_params_tools','forma_set_param','forma_var','motion_feel']
tests={'focus':['contract','--test','it','--',*[x+'::' for x in filters]],
       'explore':['exact-explore-engine','--no-fail-fast']}
output_file='supplement.json'
if sys.argv[1:]==['--session']:
    tests={'session':['exact-session','--no-fail-fast']}
    output_file='session.json'
result={}
for label,args in tests.items():
    trace=work/(label+'.trace')
    trace.unlink(missing_ok=True)
    cmd=['cargo','test','--offline','--locked','-p',*args]
    log=work/(label+'.log')
    with log.open('w') as f:
        proc=subprocess.run(cmd,cwd=overlay,env=dict(env,CL_PARAMS_TRACE=str(trace)),stdout=f,stderr=subprocess.STDOUT)
    output=log.read_text()
    results=re.findall(r'(?m)^test \S+ \.\.\. (ok|FAILED|ignored)',output)
    result[label]=dict(command=' '.join(cmd),exit=proc.returncode,
                       counts=Counter(results),
                       failed=re.findall(r'(?m)^test (\S+) \.\.\. FAILED$',output),
                       traced_processes=Counter(trace.read_text().splitlines()) if trace.exists() else {})
    print(label,proc.returncode,Counter(results),flush=True)
    (work/output_file).write_text(json.dumps(result,indent=2)+'\n')
if any(r['exit'] or not r['traced_processes'] for r in result.values()):
    sys.exit(1)
