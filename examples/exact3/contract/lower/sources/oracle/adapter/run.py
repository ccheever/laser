"""Replace only the selected bodies in an isolated copy of the workspace."""
from pathlib import Path
import os, re, shutil, subprocess, json
here=Path(__file__).resolve().parent
tree=Path(os.environ['RUST_TREE']).resolve()
work=Path.cwd()
overlay=work/'integration'
if overlay.exists():
    shutil.rmtree(overlay)
shutil.copytree(tree,overlay,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
lower=overlay/'contract/lower/src'
with (lower/'lib.rs').open('a') as f:
    f.write('\nmod graph;\nmod pack;\n')
for f in here.glob('*.rs'):
    code=f.read_text()
    original=lower/f.name
    if f.stem=='surface_signatures':
        s=original.read_text()
        code=s[s.index('/// A surface argument'):s.index('#[derive(Clone, Copy)]')]+code
    if f.stem=='fetches':
        s=original.read_text()
        code=(s[:s.index("/// Fetch's forbidden")]+s[s.index('/// A declaration, checked'):s.index("/// The parameters")]+
              s[s.index('type Signatures'):s.index('/// Where an action')]+
              code)
    if original.exists() and '#[cfg(test)]' in original.read_text():
        s=original.read_text()
        code+='\n'+s[s.index('#[cfg(test)]'):]
    original.write_text(code)
ffi=work/'libcl_ffi.rlib'
subprocess.run(['rustc','--crate-name','cl_ffi','--crate-type=rlib','--edition=2024',
                work/'abi/sources.rs','-O','-L',work,'-lstatic=sources','-o',ffi],cwd=overlay,check=True)
flags=f'-L dependency={work} --extern cl_ffi={ffi}'
env=dict(os.environ,RUSTFLAGS=flags,RUSTDOCFLAGS=flags,RUST_TEST_THREADS='2')
results={}
for package in ['contract-lower','exact-engine-origin']:
    cmd=['cargo','test','--offline','--locked','-p',package]
    trace=work/('trace-'+package)
    if trace.exists():shutil.rmtree(trace)
    trace.mkdir()
    env['CL_SOURCE_TRACE']=str(trace)
    log=work/(package+'.log')
    with log.open('w') as stream:
        r=subprocess.run(cmd,cwd=overlay,env=env,stdout=stream,stderr=subprocess.STDOUT)
    text=log.read_text()
    if r.returncode:
        print(text[-3500:])
        raise SystemExit(r.returncode)
    rows=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',text)
    passed,failed,ignored=[sum(map(int,col)) for col in zip(*rows)]
    assert passed>0 and failed==0
    results[package]=dict(command=' '.join(cmd),passed=passed,failed=failed,ignored=ignored)
    results[package]['reached']=sorted(p.name for p in trace.iterdir())
    assert results[package]['reached']
    print(package,results[package],flush=True)
(work/'integration.json').write_text(json.dumps(results))
