"""A separate package feature makes every generated K entry return early.
Build-script requests still have to complete to get a runnable test."""
from pathlib import Path
import os, re, subprocess
w=Path(os.environ["CC_WORK"])
crate=w/'adapter/engine/core-cost'
bindings=(w/'abi/library.rs').read_text()
fault,count=re.subn(r'(?m)^    let mut out_ret = .*?;\s*let st = unsafe \{.*?\};\s*LaserError::from_status\(st\)\?;\s*Ok\(out_ret\)', '    Ok(Default::default())',bindings)
assert count>0 and 'let st = unsafe' not in fault, count
(w/'no_calls.rs').write_text(fault)
env=os.environ.copy()
env['RUSTC_WRAPPER']=str(Path("oracle/link.sh").resolve())
cmd=['cargo','run','--offline','--locked','-p','exact-core-cost','--features','bypass','--example','cc_vectors']
with open(w/'bypass.log','w') as log:
    p=subprocess.run(cmd,cwd=crate,env=env,stdout=subprocess.PIPE,stderr=log)
text=(w/'bypass.log').read_text()
assert 'Running `' in text and 'error: could not compile' not in text, text[-1500:]
assert p.returncode!=0 or p.stdout!=Path("oracle/vectors.txt").read_bytes()
print(count,"early returns refused by cc_vectors")
