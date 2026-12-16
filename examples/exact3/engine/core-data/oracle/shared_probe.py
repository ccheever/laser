"""Exercise the public import from a copied crate, including during kmutate."""
from pathlib import Path
import json, os, shutil, subprocess, sys, tempfile
from native import complete, native_env

test=Path('shared/core_data_test.lsrk')
laser=os.environ['LASER']
count=test.read_text().count('pub fn test_')
with tempfile.TemporaryDirectory() as d:
    wasm=Path(d)/'shared.wasm'
    ld=shutil.which('wasm-ld')
    if ld:
        version=subprocess.check_output(['clang','-dumpversion'],text=True).split('.')[0]
        (Path(d)/('wasm-ld-'+version)).symlink_to(ld)
        os.environ['PATH']=d+os.pathsep+os.environ['PATH']
    subprocess.run([laser,'build',test,'--target=wasm32','--release','--lean','-o',wasm],check=True)
    assert int(subprocess.check_output(['node','oracle/wasm.js',wasm,'all'],timeout=30))==count>0
if sys.argv[1:]!=['fast']:
    with native_env() as env:
        r=subprocess.run([laser,'test',test,'--json','--native-timeout-ms','3600000'],env=env,text=True,stdout=subprocess.PIPE)
    print(r.stdout[:1000])
    v=json.loads(r.stdout)
    complete(v,test)
    r.check_returncode()
    assert v['ok'] and v['passed']==count
