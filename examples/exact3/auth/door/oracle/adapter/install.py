from pathlib import Path
import shutil,re,os

def install(door,abi):
    adapter=Path(__file__).parent
    env=os.environ
    env['AD_ABI']=str(abi)
    # Isolate generated unsafe FFI in its own crate. Leave the door's
    # forbid(unsafe_code) and the complete original test suite in force.
    bindings=door/'bindings'
    bindings.mkdir()
    (bindings/'Cargo.toml').write_text('''[package]
name = "ad-bindings"
version = "0.0.1"
edition = "2021"
[lib]
path = "lib.rs"
''')
    # Both crates share a single native archive. The upstream origin-start
    # build script supplies the link directive, and the generated binding
    # modules in both crates refer to the same symbols.
    start=door.parents[1]/'engine/origin-start'
    assert start.resolve()==door.parents[1].resolve()/'engine/origin-start'
    for path in (start/'src').glob('*.rs'): path.unlink()
    for path in Path('vendor/engine/origin-start/adapter').glob('*.rs'):
        shutil.copy(path,(start if path.name=='build.rs' else start/'src')/path.name)
    env['OST_LIB']=str(abi)
    shutil.copy(abi/'libdoor.a',abi/'libost.a')
    shutil.copy(abi/'door.rs',abi/'ost.rs')
    src=(abi/'door.rs').read_text()
    def trace(m):
        return m[0]+'''
    if let Some(dir) = std::env::var_os("AD_TRACE") {
        let t = std::thread::current();
        let id = t.name().unwrap_or("worker").replace('/', "_");
        thread_local! { static LOGGED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
        if !LOGGED.replace(true) {
            std::fs::write(std::path::PathBuf::from(dir).join(format!("{}--FN", id)), []).unwrap();
        }
    }'''.replace('FN',m[1])
    src,n=re.subn(r'^pub fn (ad_\w+)\([^\n]*\n(?:    [^\n]*\n)*?    LaserError::from_status\(st\)\?;',trace,src,flags=re.M)
    assert n
    from .perturb import insert
    src=insert(src)
    def skip(m):
        return m[0]+"""
    static ONCE: std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
    if std::env::var("AD_SKIP").as_deref()==Ok("%s")
        && std::env::var("AD_THREAD").map_or(true,|v|std::thread::current().name()==Some(v.as_str()))
        && !ONCE.swap(true,std::sync::atomic::Ordering::Relaxed) {
        return Err(LaserError::Fail(987654));
    }
""" % m[1]
    src,count=re.subn(r'^pub fn (ad_\w+)\(.*\{',skip,src,flags=re.M)
    assert count==n
    (bindings/'lib.rs').write_text(src)
    manifest=door/'Cargo.toml'
    manifest.write_text(manifest.read_text().replace('[dependencies]\n','[dependencies]\nad-bindings = { path = "bindings" }\n'))
    lock=door.parents[1]/'Cargo.lock'
    data=lock.read_text()
    assert lock.is_symlink()
    lock.unlink()
    key='name = "exact-auth-door"\nversion = "0.1.0"\ndependencies = [\n'
    assert data.count(key)==1
    lock.write_text(data.replace(key,key+' "ad-bindings",\n')+'\n[[package]]\nname = "ad-bindings"\nversion = "0.0.1"\n')
    for path in adapter.glob('*.rs'):
        if path.name=='link.rs': continue
        dst=door/'src'/path.name
        old=dst.read_text()
        tests=old[old.index('#[cfg(test)]'):] if '#[cfg(test)]' in old else ''
        dst.write_text(path.read_text()+'\n'+tests)
    with (door/'src/work.rs').open('a') as dst:
        dst.write('\n'+(adapter/'reader.inc').read_text())
    from . import bridges
    bridges.shared(door/'src')
    with (door/'src/shared.rs').open('a') as shared:
        shared.write('\n'+(adapter/'counters.inc').read_text())
    from . import door as driver
    driver.install(door/'src')
    for name in ('sign_in','work','refresh','door'):
        path=door/'src'/(name+'.rs')
        code=path.read_text()
        for queue in ('steps','work','refresh.parked','refresh.steps','calls','replies'):
            code=code.replace(f'self.{queue}.push(',f'crate::shared::enqueue(&mut self.{queue},')
        path.write_text(code)
