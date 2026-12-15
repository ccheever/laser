from collections import Counter
from pathlib import Path
import os,json,re,shutil,subprocess,hashlib
here=Path(__file__).resolve().parent

def link(work,ref,src):
    ffi=src.parent/'cd_ffi'
    ffi.mkdir()
    # A cached build script can still watch a different checkout's archive.
    # Give each implementation and generated ABI a distinct Cargo identity.
    digest=hashlib.sha256((work/'libdiagnostics.a').read_bytes()+(work/'abi/diagnostics.rs').read_bytes()).hexdigest()
    version='0.1.0-k'+digest
    (ffi/'Cargo.toml').write_text(f'[package]\nname="cd-ffi"\nversion="{version}"\nedition="2024"\n[lib]\npath="diagnostics.rs"\n')
    (ffi/'build.rs').write_text('// '+digest+'\n'+'''fn main(){
        println!("cargo:rerun-if-changed=build.rs");
        println!("cargo:rerun-if-env-changed=CD_LIB");
        println!("cargo:rustc-link-search=native={}",std::env::var("CD_LIB").unwrap());
        println!("cargo:rustc-link-lib=static=diagnostics");
        println!("cargo:rerun-if-changed={}/libdiagnostics.a",std::env::var("CD_LIB").unwrap());
    }''')
    shutil.copyfile(work/'abi/diagnostics.rs',ffi/'diagnostics.rs')
    with (src.parent/'Cargo.toml').open('a') as f:f.write('\n[dependencies.cd-ffi]\npath="cd_ffi"\n')
    lock=ref/'Cargo.lock'
    s=lock.read_text()
    i=s.index('dependencies = [',s.index('name = "contract-lower"'))+len('dependencies = [')
    lock.write_text(s[:i]+'\n "cd-ffi",'+s[i:]+'\n[[package]]\nname = "cd-ffi"\nversion = "'+version+'"\n')
    os.environ["CD_LIB"]=str(work)

def install(src, test=False):
    shutil.copyfile(here/'warn_rows.rs',src/'warnings/warn_rows.rs')
    with (src/'warnings.rs').open('a') as f:f.write('\n#[allow(unused_imports,dead_code)] mod warn_rows;\n')
    shutil.copyfile(here/'rows.rs',src/'diagnostics_rows.rs')
    with (src/'lib.rs').open('a') as f:
        f.write('\n#[allow(dead_code,unused_imports)] mod diagnostics_rows;\n')
        if test:f.write('#[allow(dead_code)] mod cd_lint;\n')
    shutil.copyfile(here/'lint.rs',src/('cd_lint.rs' if test else 'lint.rs'))

def integration(work,run,stage):
    ref,src=stage()
    link(work,ref,src)
    install(src)
    results={}
    for name in ['contract-lower','exact-core-eval']:
        trace=work/(name+'.trace')
        trace.unlink(missing_ok=True)
        os.environ['CD_TRACE']=str(trace)
        cmd=['cargo','test','--offline','--locked','-p',name]
        log=run(name,cmd,ref)
        counts=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
        passed,failed,ignored=[sum(map(int,col)) for col in zip(*counts)]
        assert passed and not failed and trace.stat().st_size>0
        results[name]=dict(command=' '.join(cmd),passed=passed,failed=failed,ignored=ignored,calls=Counter(trace.read_bytes()))
        print(name,results[name],flush=True)
    del os.environ['CD_TRACE']
    return results
