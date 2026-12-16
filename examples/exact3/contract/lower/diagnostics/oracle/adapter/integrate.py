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

def visitors(src,lower):
    """Reuse official sibling installers against one generated cd_ffi crate."""
    import runpy
    w=src/'warnings'
    root=src.parent
    work=Path(os.environ['CD_LIB'])
    # Content installs a separate static binding for its standalone run.
    # Route it to the common generated binding, keeping all stock tests.
    files=[root/'Cargo.toml',root.parents[1]/'Cargo.lock']
    manifests=[f.read_bytes() for f in files]
    shutil.copyfile(work/'abi/diagnostics.rs',work/'abi/content.rs')
    runpy.run_path(str(lower/'warnings_content/oracle/install.py'))['install'](root,work)
    for path,text in zip(files,manifests):path.write_bytes(text)
    shutil.rmtree(root/'wc_ffi')
    api=w/'wc/mod.rs'
    api.write_text(api.read_text().replace('wc_ffi as api','cd_ffi as api'))
    # Only the sibling's additional reachability test is standalone.
    path=src/'warnings.rs'
    path.write_text(path.read_text().replace('#[cfg(test)] mod wc_reach;',''))
    # Layout and navigation both call their own bridge "forward".
    nav=runpy.run_path(str(lower/'warnings_navigation/oracle/adapter/install.py'))
    nav['install'](src)
    for name in nav['bodies']:
        file=w/(name+'.rs')
        file.write_text(file.read_text().replace('forward::','nav_forward::'))
    path.write_text(path.read_text().replace('mod project; mod forward;', 'mod project; mod nav_forward;'))
    file=w/'forward.rs'
    (w/'nav_forward.rs').write_text(file.read_text().replace('wn_ffi::','cd_ffi::'))

def install(src, test=False):
    import runpy
    w=src/'warnings'
    layout=Path(os.environ.get("CD_LOWER",here.parents[2]))/'warnings_layout/oracle/adapter'
    path=src/'warnings.rs'
    orig=path.read_text()
    if not test:
        lower=layout.parents[2]
        # Keep build.rs and both vocabulary inputs identical to the reference
        # stage. Cargo can reuse a build-script binary across the two roots.
        # Only the explicit module below is compiled as the tags adapter.
        build=src.parent/'build.rs'
        original=build.read_bytes()
        runpy.run_path(str(lower/'tags/oracle/adapter/install.py'))['install'](src)
        build.write_bytes(original)
        for file in [src/'tags.rs',src/'roles.rs',src/'spelling.rs',*(src/'tags').glob('*.rs')]:
            text=file.read_text()
            if 'cl_ffi::' in text:file.write_text(text.replace('cl_ffi::','cd_ffi::'))
        (src/'tags.rs').rename(src/'tags/mod.rs')
        shutil.copyfile(src/'patterns.txt',src/'tags.rs')
        lib=src/'lib.rs'
        text=lib.read_text()
        assert text.count('pub mod tags;')==1
        lib.write_text(text.replace('pub mod tags;', '#[path="tags/mod.rs"]\npub mod tags;'))
        front=orig[:orig.index('/// What V11')]
        cap=re.search(r'const CL_MAX_WARNINGS: u32=(\d+)',(here.parents[1]/'clock.lsrk').read_text())[1]
        front=re.sub(r'pub const MAX_WARNINGS: usize = \d+;',f'pub const MAX_WARNINGS: usize = {cap};',front)
        path.write_text(front+(here/'warnings.rs').read_text()+orig[orig.index('#[cfg(test)]'):])
        visitors(src,lower)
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
    rows=(here/'rows.rs').read_text()
    (src/'diagnostics_rows.rs').write_text(rows if test else rows.split('#[test]')[0])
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
        assert passed==len(re.findall(r'^test .+ \.\.\. ok$',log,re.M))
        assert ignored==len(re.findall(r'^test .+ \.\.\. ignored',log,re.M))
        ops=set(trace.read_bytes())
        if name=='contract-lower':
            assert {2,8,16,18,21,22,23,24,25}<=ops
            assert 'Running tests/authoring_diagnostics.rs' in log
        else:assert {8,12,14,24}<=ops
        results[name]=dict(command=' '.join(cmd),passed=passed,failed=failed,ignored=ignored,calls=Counter(trace.read_bytes()))
        print(name,results[name],flush=True)
    del os.environ['CD_TRACE']
    install_entries(src)
    results["supplement"]=check_entries(ref,work,run)
    return results

def install_entries(src):
    shutil.copyfile(here/'entries.rs',src/'warnings/audit.rs')
    with (src/'warnings.rs').open('a') as f:f.write('\n#[cfg(test)] mod audit;\n')

def check_entries(ref,work,run,original=False):
    key='original-entries' if original else 'integrated-entries'
    case='warnings::audit::entries'
    trace=work/(key+'.trace')
    trace.unlink(missing_ok=True)
    if not original:os.environ['CD_TRACE']=str(trace)
    log=run(key,['cargo','test','--offline','--locked','-p','contract-lower','--lib',case],ref)
    assert case+' ... ok' in log
    if original:return
    del os.environ['CD_TRACE']
    calls=Counter(trace.read_bytes())
    binary=re.search(r'Running unittests src/lib.rs \((.+)\)',log)[1]
    skips=[8,9,10,11,12,20,21,22,23,25]
    assert set(skips)<=set(calls),calls
    for op in skips:
        os.environ['CD_BYPASS']=str(op)
        log=run('skip-integrated-'+str(op),[binary,'--exact',case],ref,fail=True)
        assert case+' ... FAILED' in log,log
    del os.environ['CD_BYPASS']
    print('integrated entry skips refused',skips,flush=True)
    return dict(test=case,calls=calls,skips=skips)
