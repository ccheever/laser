"""Link the generated ABI into just the scratch copy of contract-lower."""
from pathlib import Path
import os, re, json, shutil, subprocess, sys
here=Path(__file__).resolve().parent
tree=Path(os.environ['RUST_TREE']).resolve()
work=Path.cwd()
dst=work/'integrated'
if dst.exists(): shutil.rmtree(dst)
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
# Record the names of ABI functions actually called, once per process.
def traced(m):
    if m[1] not in entries: return m[0]
    return m[0]+"""
    static BYPASS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *BYPASS.get_or_init(|| std::env::var("TRANSFORMS_BYPASS").as_deref()==Ok(""" + chr(34) + m[1] + chr(34) + """)) {
        static HIT: std::sync::Once = std::sync::Once::new();
        HIT.call_once(|| std::fs::write(std::env::var("TRANSFORMS_HIT").unwrap(), """ + chr(34) + m[1] + chr(34) + """).unwrap());
        return Ok(Default::default());
    }
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        use std::io::Write;
        if let Ok(p)=std::env::var("TRANSFORMS_TRACE") {
            let mut out=std::fs::OpenOptions::new().append(true).create(true).open(p).unwrap();
            writeln!(out,"""+'"' + m[1] + '"'+""").unwrap();
        }
    });
"""
body='\n'.join((here.parents[1]/f).read_text() for f in (here.parents[1]/'sources.txt').read_text().split())
entries=set(re.findall(r'@export_abi\s+pub fn (cl_\w+)',body))
(work/'entries.json').write_text(json.dumps(sorted(entries)))
abi=(work/'abi/transforms.rs').read_text()
(ffi/'transforms.rs').write_text(re.sub(r'^pub fn (cl_\w+)\(.*?\{', traced, abi,flags=re.M))
with (lower/'Cargo.toml').open('a') as f:
    f.write('\n[dependencies.cl-ffi]\npath = "cl_ffi"\n')
lock=dst/'Cargo.lock'
s=lock.read_text()
pos=s.index('dependencies = [',s.index('name = "contract-lower"'))+len('dependencies = [')
lock.write_text(s[:pos]+'\n "cl-ffi",'+s[pos:]+'\n[[package]]\nname = "cl-ffi"\nversion = "0.1.0"\n')
src=lower/'src'
with (src/'lib.rs').open('a') as f:
    f.write('\nmod projection;\n#[path="tree.rs"] mod tx_tree;\n')
for path in here.glob('*.rs'):
    target=src/path.name
    if target.exists():
        orig=target.read_text()
        tests=orig[orig.index('#[cfg(test)]'):] if '#[cfg(test)]' in orig else ''
        impl=path.read_text()
        if path.stem=='native_typed':
            decl=orig[orig.index('/// What marks'):orig.index('pub(crate) fn declared')]
            marker=re.search(r'CL_EVENT_MARKER: Slice\[u8\]=b("[^"]+")',(here.parents[1]/'native_typed.lsrk').read_text())[1]
            decl=re.sub(r'EVENT_MARKER: &str = ".*?"', 'EVENT_MARKER: &str = '+marker,decl)
            impl=impl.replace('// DECLARATION',decl)
        target.write_text(impl+'\n'+tests)
        assert target.read_text().endswith(tests)
    else:
        shutil.copyfile(path,target)
results={}
env=dict(os.environ,TRANSFORMS_LIB=str(work),RUST_TEST_THREADS='2')
for name in ['contract-lower','exact-engine-origin']:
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
