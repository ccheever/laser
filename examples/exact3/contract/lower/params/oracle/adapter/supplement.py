"""Additional controls for a completed check.sh overlay. Preserve nonzero exits."""
from pathlib import Path
from collections import Counter
import hashlib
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
if 'CL_FIXTURE_ROOT' in env:
    env['TMPDIR']=env['CL_FIXTURE_ROOT']
filters=['forma_base_expression','forma_base_scale','forma_base_shadow',
         'forma_motion','forma_native_params','forma_package_params','forma_params',
         'forma_params_scope','forma_params_tools','forma_set_param','forma_var','motion_feel']
tests={'focus':['contract','--test','it','--',*[x+'::' for x in filters]],
       'explore':['exact-explore-engine','--no-fail-fast']}
output_file='supplement.json'
if sys.argv[1:]==['--collections']:
    env['CARGO_NET_OFFLINE']='true'
    tests={'focus':tests['focus'],
           'origin':['exact-engine-origin','--no-fail-fast'],
           'writer':['exact-partition-writer','--no-fail-fast']}
    output_file='collections.json'
if sys.argv[1:]==['--origin']:
    env['CARGO_NET_OFFLINE']='true'
    tests={'origin':['exact-engine-origin','--no-fail-fast']}
    output_file='origin.json'
if sys.argv[1:]==['--session']:
    env['CARGO_NET_OFFLINE']='true'
    with (work/'session-prebuild.log').open('w') as stream:
        subprocess.run(['cargo','build','--offline','--locked','-p','exact-cli','--bins'],
                       cwd=overlay,env=env,stdout=stream,stderr=subprocess.STDOUT,check=True)
    env['EXACT_SESSION_TEST_PREBUILT']='1'
    tests={'session': ['exact-session','--no-fail-fast']}
    output_file='session.json'
    # A resident creates a temporary socket with a PID and nanosecond suffix.
    # The spelling of an absolute path matters for Darwin's 103-byte limit.
    if 'CL_SESSION_TMP' in env:
        env['TMPDIR']=env['CL_SESSION_TMP']
result={}
for label,args in tests.items():
    trace=work/(label+'.trace')
    trace.unlink(missing_ok=True)
    cmd=['cargo','test','--offline','--locked','-p',*args]
    log=work/(label+'.log')
    with log.open('w') as f:
        proc=subprocess.run(cmd,cwd=overlay,env=dict(env,CL_PARAMS_TRACE=str(trace)),stdout=f,stderr=subprocess.STDOUT)
    output=log.read_text()
    results=re.findall(r'(?m)^test .+? \.\.\. (ok|FAILED|ignored)',output)
    if proc.returncode==0:
        summaries=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',output)
        totals=[sum(map(int,col)) for col in zip(*summaries)]
        assert results and totals==[results.count(k) for k in ['ok','FAILED','ignored']], label
    result[label]=dict(command=' '.join(cmd),exit=proc.returncode,
                       counts=Counter(results),
                       failed=re.findall(r'(?m)^test (.+?) \.\.\. FAILED$',output),
                       traced_processes=Counter(trace.read_text().splitlines()) if trace.exists() else {})
    if label=='origin':
        result[label]['source_sha256']=hashlib.sha256((work/'params.lsrk').read_bytes()).hexdigest()
        result[label]['library_sha256']=hashlib.sha256((work/'libparams.a').read_bytes()).hexdigest()
        if proc.returncode==0:
            lower=json.loads((work/'integration.json').read_text())['suites']['contract-lower']
            # The lower diagnostics now classify rows inside the K
            # candidate query. Origin still uses the direct row ABI.
            for entry in ['ffi::cl_var_tokens_candidates','ffi::cl_motion_folded',
                          'ffi::cl_motion_text','ffi::cl_scale_values','ffi::cl_scale_tuples']:
                assert lower['traced_processes'].get(entry,0)>0, entry
            for entry in ['ffi::cl_motion_is_row','ffi::cl_motion_design','ffi::cl_scale_values']:
                assert result[label]['traced_processes'].get(entry,0)>0, entry
    print(label,proc.returncode,Counter(results),flush=True)
    (work/output_file).write_text(json.dumps(result,indent=2)+'\n')
if any(r['exit'] or not r['traced_processes'] for r in result.values()):
    sys.exit(1)
