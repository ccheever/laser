from pathlib import Path
import json,os,platform,re,hashlib
s=Path(os.environ['S'])
def count(file,regex):
    return sum(map(int,re.findall(regex,(s/file).read_text())))
build=(s/'build.log').read_text()
a,n,r=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual',build).groups())
assert a+r==n
result=dict(compiler=Path(os.environ['KPORT']+'/compiler-pin').read_text().strip(),
    exact3='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',host=platform.platform(),
    rung1=dict(command='laser build device.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libgd.a',approved=a,residual=r),
    rung2=dict(command='python3 oracle/harvest.py && vectors-bin && python3 oracle/arms.py wire',
        reference_tests=count('stock.log',r'test result: ok. (\d+) passed'),
        vector_sha256=hashlib.sha256((s/'vectors').read_bytes()).hexdigest(),
        direct_tests=count('direct.log',r'(\d+)/\d+ passed'),
        wasm_tests=count('wasm.log',r'(\d+) wasm tests'),
        mutations=(s/'mutations.log').read_text().count('killed ')),
    rung3=dict(tests=0,dependent_tests=0))
for key in ['wire','validation']:
    if (s/(key+'.json')).exists(): result['rung2'][key]=json.loads((s/(key+'.json')).read_text())
Path('evidence.json').write_text(json.dumps(result,indent=2)+'\n')
