"""Link the generated ABI into just the scratch copy of contract-lower."""
from pathlib import Path
import os, re, json, shutil, subprocess, sys
here=Path(__file__).resolve().parent
tree=Path(os.environ['RUST_TREE']).resolve()
work=Path.cwd()
dst=work/'integrated'
shutil.copytree(tree,dst,dirs_exist_ok=True,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
lower=dst/'contract/lower'
ffi=lower/'cl_ffi'
ffi.mkdir(exist_ok=True)
(ffi/'Cargo.toml').write_text("""[package]
name = "cl-ffi"
edition = "2024"
version = "0.1.0"
[lib]
path = "transforms.rs"
""")
(ffi/'build.rs').write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}", std::env::var("TRANSFORMS_LIB").unwrap());
    println!("cargo:rustc-link-lib=static=transforms");
}
''')
shutil.copyfile(work/'abi/transforms.rs',ffi/'transforms.rs')
with (lower/'Cargo.toml').open('a') as f:
    f.write('\n[dependencies.cl-ffi]\npath = "cl_ffi"\n')
lock=dst/'Cargo.lock'
s=lock.read_text()
pos=s.index('dependencies = [',s.index('name = "contract-lower"'))+len('dependencies = [')
lock.write_text(s[:pos]+'\n "cl-ffi",'+s[pos:]+'\n[[package]]\nname = "cl-ffi"\nversion = "0.1.0"\n')
src=lower/'src'
with (src/'lib.rs').open('a') as f:
    f.write('\nmod projection;\n')
for path in here.glob('*.rs'):
    target=src/path.name
    if target.exists():
        orig=target.read_text()
        tests=orig[orig.index('#[cfg(test)]'):] if '#[cfg(test)]' in orig else ''
        impl=path.read_text()
        if path.stem=='native':
            impl=orig[:orig.index('/// HTML')] + impl + orig[orig.index('/// The tag a module'):orig.index('#[cfg(test)]')]
        if path.stem=='native_typed':
            decl=orig[orig.index('/// What marks'):orig.index('pub(crate) fn declared')]
            impl=impl.replace('// DECLARATION',decl)
        target.write_text(impl+'\n'+tests)
        assert target.read_text().endswith(tests)
    else:
        shutil.copyfile(path,target)
results={}
env=dict(os.environ,TRANSFORMS_LIB=str(work),RUST_TEST_THREADS='2')
for name in ['contract-lower','exact-explore-engine']:
    cmd=['cargo','test','--offline','--locked','-p',name]
    trace=work/(name+'.trace')
    trace.unlink(missing_ok=True)
    env['TRANSFORMS_TRACE']=str(trace)
    log=work/(name+'.log')
    with log.open('w') as f:
        p=subprocess.run(cmd,cwd=dst,env=env,stdout=f,stderr=subprocess.STDOUT)
    if p.returncode:
        print(log.read_text()[-4000:])
        sys.exit(p.returncode)
    counts=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',log.read_text())
    passed,failed,ignored=[sum(map(int,col)) for col in zip(*counts)]
    assert passed and not failed and trace.exists()
    results[name]=dict(command=' '.join(cmd),passed=passed,failed=failed,ignored=ignored,
                       reached=sorted(set(trace.read_text().splitlines())))
    print(name,results[name],flush=True)
(work/'integration.json').write_text(json.dumps(results))
