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
    import runpy
    w=src/'warnings'
    layout=Path(os.environ.get("CD_LOWER",here.parents[2]))/'warnings_layout/oracle/adapter'
    path=src/'warnings.rs'
    orig=path.read_text()
    if not test:
        front=orig[:orig.index('/// What V11')]
        boxes=re.search(r'fn cl_wl_box.*?b"([^"]+)"',(layout.parents[1]/'access.lsrk').read_text(),re.S)[1]
        front+='const BOXES:&[&str]=&'+json.dumps(boxes.split('|'))+';\n'
        path.write_text(front+(here/'warnings.rs').read_text()+orig[orig.index('#[cfg(test)]'):])
        for file in ['projection','view','checked','drag','forward']:
            text=(layout/(file+'.rs')).read_text().replace('wl_ffi::','cd_ffi::')
            if file=='forward':text=text.split('#[cfg(test)]')[0]
            (w/(file+'.rs')).write_text(text)
        with path.open('a') as f:f.write('\nmod projection; mod forward;\n')
        runpy.run_path(str(layout/'integrate.py'))['replace'](src,w)
    shutil.copyfile(here/'schedule.rs',w/'schedule.rs')
    with path.open('a') as f:f.write('\n#[allow(dead_code)] mod schedule;\n')
    shutil.copyfile(here/'warn_rows.rs' ,src/'warnings/warn_rows.rs')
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
