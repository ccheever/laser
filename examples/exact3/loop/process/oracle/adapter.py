import re
import shutil
from pathlib import Path

def replace(source, fn, code):
    start=source.index('fn '+fn+'(')
    left=source.index('{',start)
    right=source.index('\n}',left)
    return source[:left+1]+'\n'+code+source[right:]

def install(dest,d):
    src=dest/'loop/src'
    shutil.copy('oracle/adapter/lease.rs',src/'lease.rs')
    shutil.copy(d/'abi/process.rs',src/'process_k.rs')
    shutil.copy(d/'libprocess.a',dest/'loop')
    shutil.copy(d/'digest_abi/digest.rs',src/'digest_k.rs')
    shutil.copy(d/'libdigest.a',dest/'loop')
    shutil.copy(d/'fixture_abi/fixture.rs',src/'fixture_k.rs')
    shutil.copy(d/'libfixture.a',dest/'loop')
    shutil.copy('oracle/adapter/fixture.rs',src/'test_environment.rs')
    lib=src/'lib.rs'
    lib.write_text(lib.read_text().replace('mod test_environment;','mod fixture_support;\n#[cfg(test)] mod fixture_k;\n#[cfg(test)] mod test_environment;'))
    build=dest/'loop/build.rs'
    build.write_text(build.read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search=native={}", std::env::var("CARGO_MANIFEST_DIR").unwrap());
    println!("cargo:rustc-link-lib=static=process");
    println!("cargo:rustc-link-lib=static=fixture");
    println!("cargo:rustc-link-lib=static=digest");'''))
    p=src/'process.rs'
    body=p.read_text()+'\n#[path="process_k.rs"] pub(crate) mod k;\n'
    body+=Path('oracle/adapter/usage.rs').read_text()
    body=replace(body,'scrubbed','k::ffi::lo_process_scrubbed(name.as_bytes()).unwrap()')
    body=replace(body,'stopped','k::ffi::lo_process_reason(reason.as_bytes()).unwrap()!=0')
    body=replace(body,'tail','log[k::ffi::lo_process_tail(log.as_bytes(),limit as u64).unwrap() as usize..].to_owned()')
    body=body.replace('log.starts_with("budget-exceeded")','k::ffi::lo_process_reason(log.as_bytes()).unwrap()==2')
    body=replace(body,'run_observed_with_utf8',Path('oracle/adapter/run.rs').read_text())
    body=replace(body,'reap_child_groups_for',Path('oracle/adapter/reap.rs').read_text())
    body=replace(body,'leader_matches',r"""
    let out=run_ps(&["-ww","-o","lstart=,args=","-p",&pgid.to_string()])?;
    match k::ffi::lo_process_identity(&out.stdout,token.as_bytes(),lstart.as_bytes()).unwrap() {
        0=>None,1=>Some(false),2=>Some(true),_=>unreachable!(),
    }""")
    body=replace(body,'cargo_configuration',Path('oracle/adapter/home.rs').read_text())
    body=replace(body,'configuration_digest',Path('oracle/adapter/configuration.rs').read_text())
    first=body.index('fn configuration_file(')
    end=body.index('\n}',first)+2
    body=body[:first]+body[end:]+'\n#[path="digest_k.rs"] mod digest_k;\n'
    from commands import commands
    body=commands(body,replace)
    left=body.index('struct Watch {')
    right=body.index('#[cfg(unix)]\nfn spawn_lock()',left)
    body=body[:left]+Path('oracle/adapter/watch.rs').read_text()+'\n'+body[right:]
    left=body.index('    #[cfg(unix)]\n    fn start_with(')
    right=body.index('\n}',left)
    body=body[:left]+body[right:]
    left=body.index('#[cfg(unix)]\nimpl Drop for Watch')
    right=body.index('\n}',left)+2
    body=body[:left]+body[right:]
    body+="""
pub(crate) fn lo_failure(code:u64) -> String {
    let mut bytes=[0;128];
    let n=k::ffi::lo_process_failure_text(code,&mut bytes).unwrap() as usize;
    assert!(n>0);
    std::str::from_utf8(&bytes[..n]).unwrap().to_owned()
}
"""
    p.write_text(body)
