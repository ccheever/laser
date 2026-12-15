from pathlib import Path
import os, shutil, subprocess, sys, re, json
env=os.environ
work=Path(env['TMPDIR']).resolve()
tree=work/'exact'
root=Path(env['RUST_TREE'])
src=tree/'web/src'

def install(original, entries=True):
    if not tree.exists():
        shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target','node_modules'))
    lib=(root/'web/src/lib.rs').read_text()
    line='mod mode_facts;\n'
    shutil.copyfile('oracle/adapter/facts.rs',src/'mode_facts.rs')
    if original:
        shutil.copy(root/"web/build.rs",tree/"web/build.rs")
        line+='''#[path="mode.rs"] mod stock_mode;
#[path="window_mode.rs"] mod stock_window;
mod observe;
pub(crate) use observe::{mode,window_mode};'''
        shutil.copyfile('oracle/observe.rs',src/'observe.rs')
    else:
        link(entries)
        line+='extern crate web_modes_abi as k;\nmod mode_adapter;\npub(crate) use mode_adapter::{mode,window_mode};'
    if entries:
        entries=Path('oracle/entries.rs').read_text()
        if not original:
            at=entries.index("fn calls(")
            end=entries.index("fn observed",at)
            entries=entries[:at]+"""
fn calls(export: &str) -> Option<usize> { Some(crate::k::calls(export)) }
fn incidental() { assert!(!crate::k::web_modes_any(&[]).unwrap()); }
"""+entries[end:]
        shape=Path("oracle/shape.rs").read_text()
        shape+=("""
fn count(_: &[u8], expected: u32) -> u32 { expected }
fn first_request(_: u32, _: u32, expected: u32) -> u32 { expected }
""" if original else Path("oracle/shape_link.rs").read_text())
        (src/'mode_shape.rs').write_text(shape)
        line+='\n#[cfg(test)] mod mode_shape;\n'
        (src/'mode_entries.rs').write_text(entries)
        line+='\n#[cfg(test)] mod mode_entries;\n'
    (src/'lib.rs').write_text(lib.replace('pub(crate) mod mode;',line).replace('mod window_mode;',''))

def suite(label,args):
    dest=work/label
    if dest.exists(): shutil.rmtree(dest)
    dest.mkdir()
    log=work/(label+'.log')
    print('running',label,flush=True)
    with log.open('w') as out:
        rc=subprocess.run(['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-static-web',*args],
            cwd=tree,env=dict(env,EXACT_MODE_PINS_OUT=str(dest),MODE_TRACE=str(dest/'trace'),CARGO_PROFILE_TEST_DEBUG='0'),
            stdout=out,stderr=subprocess.STDOUT).returncode
    print(label,rc,log.read_text()[-700:],flush=True)
    return rc

if __name__=='__main__':
    install(True)
    suite('capture',['--test','mode_pins','--','--include-ignored','--test-threads=1'])
    suite('census',['--lib','mode_census_tests','--','--nocapture'])

def link(entries):
    # Keep unsafe compiler-generated glue in its own rlib.
    abi=work/'bindings.rs'
    layer=re.search(r'WEB_MODES_LAYER: Slice\[u8\]=b(".*")',Path('ink.lsrk').read_text())[1]
    bindings=(work/'webmodes.rs').read_text()
    if entries:
        # Count each successful export independently. An unrelated K
        # helper must never satisfy the guard of the operation under test.
        marker="LaserError::from_status(st)?;"
        def instrument(m):
            return m[0]+f' crate::HITS.with(|hits| hits.borrow_mut().push("{m[1]}"));'
        pattern=r"let st = unsafe \{ laser_(\w+)\(.*\n    "+re.escape(marker)
        bindings,hits=re.subn(pattern,instrument,bindings)
        assert hits and hits==bindings.count(marker)
        bindings+="""
thread_local! {
    static HITS: std::cell::RefCell<Vec<&'static str>> = const { std::cell::RefCell::new(Vec::new()) };
}
pub fn calls(export: &str) -> usize {
    HITS.with(|hits| hits.borrow().iter().filter(|&&name| name==export).count())
}
"""
    abi.write_text(bindings+f'\npub const LAYER:&str={layer};\n')
    archive=work/'libweb_modes_abi.rlib'
    subprocess.run(['rustc','--edition=2021','--crate-type=rlib','--crate-name','web_modes_abi',
                    '-L','native='+str(work),'-lstatic=webmodes',abi,'-o',archive],check=True)
    shutil.copy('oracle/adapter/lib.rs',src/'mode_adapter.rs')
    path=tree/'web/build.rs'
    path.write_text((root/'web/build.rs').read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}", env!("TMPDIR"));
    println!("cargo:rerun-if-changed={}/libweb_modes_abi.rlib", env!("TMPDIR"));'''))
