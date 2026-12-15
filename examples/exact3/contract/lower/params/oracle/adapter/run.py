"""Install forwarding bodies only in an isolated copy of the reference."""
from pathlib import Path
import collections, json, os, re, shutil, subprocess
work=Path.cwd()
tree=Path(os.environ['RUST_TREE']).resolve()
adapter=Path(__file__).resolve().parent
overlay=work/'overlay'
if overlay.exists():
    shutil.rmtree(overlay)
shutil.copytree(tree,overlay,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
lower=overlay/'contract/lower/src'
replaced=[]
def replace(module,bindings):
    path=lower/(module+'.rs')
    original=path.read_text()
    content=original
    src=(adapter/(bindings+'.rs')).read_text()
    for part in re.finditer(r'(?ms)^(?:pub(?:\(crate\))? )?fn (\w+)\b.*?^}',src):
        name=part[1]
        pattern=r'(?ms)^(?:pub(?:\(crate\))? )?fn '+name+r'\b.*?^}'
        mark=f'{module}::{name}'
        traced=part[0].replace('{','{\n    cl_ffi::trace("'+mark+'");',1)
        content,n=re.subn(pattern,lambda _:traced,content)
        assert n==1,name
        replaced.append(module+'::'+name)
    if '#[cfg(test)]' in original:
        assert content.endswith(original[original.index('#[cfg(test)]'):])
    path.write_text(content)
replace('params','names')
replace('params/rewrite','word')
replace('motion','motion')
replace('var_tokens','vars')
replace('scale','scale')
(work/'forward.rs').write_text((work/'abi/params.rs').read_text()+'\n'+(adapter/'abi.rs').read_text())
ffi=work/'libcl_ffi.rlib'
subprocess.run(['rustc','--edition=2024','--crate-type=rlib','--crate-name','cl_ffi',
                work/'forward.rs','-O','-L',work,'-l','static=params','-o',ffi],
               cwd=overlay,check=True)
flags=f'-L dependency={work} --extern cl_ffi={ffi}'
env=dict(os.environ,RUSTFLAGS=flags,RUSTDOCFLAGS=flags,RUST_TEST_THREADS='2')
suites={}
for name in ['contract-lower','contract']:
    cmd=['cargo','test','--offline','--locked','-p',name]
    log=work/(name+'.log')
    trace=work/(name+'.trace')
    trace.unlink(missing_ok=True)
    env['CL_PARAMS_TRACE']=str(trace)
    with log.open('w') as stream:
        result=subprocess.run(cmd,cwd=overlay,env=env,stdout=stream,stderr=subprocess.STDOUT)
    text=log.read_text()
    if result.returncode:
        raise SystemExit(text[-4000:])
    totals=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',text)
    passed,failed,ignored=[sum(map(int,col)) for col in zip(*totals)]
    assert passed>0 and failed==0
    suites[name]=dict(command=' '.join(cmd),passed=passed,failed=failed,ignored=ignored,
                      trace=collections.Counter(trace.read_text().splitlines()))
    print(name,suites[name],flush=True)
(work/'integration.json').write_text(json.dumps(dict(suites=suites,replaced=replaced)))
