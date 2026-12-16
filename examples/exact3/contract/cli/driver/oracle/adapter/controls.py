"""Perturb one generated return at a time after the K call in a test build."""
import json
import os
import re
import subprocess
import sys
from suite import work, root, src, lead, tree

adapter=root/'oracle/adapter'
os.environ.pop('EXACT_BAKE_PACKAGE_DIR',None)
os.environ.pop('DRIVER_PROBE',None)
original=(root/'oracle/harvest.rs').read_text()
source=re.sub(r'#\[path = "([^"]+)"\]', lambda m:f'#[path = "{(root/"oracle"/m[1]).resolve()}"]',original)
source=source.replace('fn main() {','fn main() {\n    extra();')
(work/'probe.rs').write_text(source+'\n'+(adapter/'probe.rs').read_text())

def build(args,name):
    command=(work/(args+'.args')).read_text().splitlines()
    command[command.index('-o')+1]=name
    command[command.index(str(root/'oracle/harvest.rs'))]='probe.rs'
    subprocess.run(['rustc',*command],cwd=work,check=True)
    return subprocess.check_output(['./'+name],cwd=work,timeout=45)

expected=build('harvest','probe-stock')
(work/'probe-stock.tsv').write_bytes(expected)
if sys.argv[1:]==['stock']: sys.exit()
observed=build('adapted','probe-adapter')
assert expected==observed, 'additional driver probes differ'
calls=set()
for f in ['lib','driver','testing','properties','driver_shape','display']:
    calls.update(re.findall(r'\b(?:k|cli_k)::(cli_\w+)', (src/(f+'.rs')).read_text()))
bindings=(work/'abi/driver.rs').read_text()
for name in sorted(calls):
    start=bindings.index('pub fn '+name+'(')
    end=bindings.index('\n}',start)
    function=bindings[start:end]
    ret=re.search(r'Result<(\w+),',function)[1]
    bad={'bool':'!out_ret','i64':'-2','u32':'u32::MAX'}[ret]
    if name=='cli_rerun_if_changed': bad='0'
    if name=='cli_fix_uses': bad='1'
    if name=='cli_bake_with_warnings': bad='out_ret ^ 2'
    assert function.count('Ok(out_ret)')==1
    test=f'if std::env::var("DRIVER_PROBE").as_deref()==Ok("{name}") {{ return Ok({bad}); }}\n    Ok(out_ret)'
    bindings=bindings[:start]+function.replace('Ok(out_ret)',test)+bindings[end:]
(work/'probe_bindings.rs').write_text(bindings)
lib=work/'libcli_k.rlib'
saved=lib.read_bytes()
try:
    subprocess.run(['rustc','--edition=2024','--crate-name','cli_k','--crate-type','rlib','-O',
                    'probe_bindings.rs','-L','native=.','-l','static=driver','-o',lib],check=True,cwd=work)
    (src/'lib.rs').touch()
    # Relink the very same adapter with the fault injection disabled.
    subprocess.run([sys.executable,adapter/'compare.py'],check=True,cwd=work)
    assert build('adapted','probe-controls')==expected
    refused=[]
    missed=[]
    for name in sorted(calls):
        p=subprocess.run(['./probe-controls'],cwd=work,env={**os.environ,'DRIVER_PROBE':name},
                         stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=30)
        if p.returncode!=0 or p.stdout!=expected:
            refused.append(name)
        else:
            missed.append(name)
    print(json.dumps(dict(returns=len(calls),refused=refused,missed=missed)))
    assert not missed,missed
finally:
    lib.write_bytes(saved)
    (src/'lib.rs').touch()
