"""Extra host-only builds of the original Swift fixtures. Never launch a device."""
from pathlib import Path
import integration as i

def between(source,start,end):
    return source[source.index(start):source.index(end,source.index(start))]

def run():
    tests=i.tool/'tests'
    motion=(tests/'motion_ios.rs').read_text()
    probe=(tests/'motion_ios/probe.rs').read_text()
    scroll=(tests/'scroll_edge.rs').read_text()
    # Keep the simulator tests intact. Construct an additional test executable
    # containing the setup and compile stages, without any device operations.
    adapter=(i.adapter/'motion.rs').read_text()
    code='''#![allow(unused,dead_code)]
pub use exact_apple_tool::{root,Result,Failure};
mod windows_abi {
    #[link(name="windows",kind="static")]
    extern "C" {}
''' + (i.adapter/'bridge.rs').read_text() + '''
}
mod motion {
''' + adapter[:adapter.index('pub(super) const')] + adapter[adapter.index('pub(super) fn select('):] + '\n}\n'
    code+=between(motion,'const MOTION_APP_SOURCE','fn compile_contract')
    code+='mod runtime_fixture { use super::{root as repo_root,motion,MOTION_APP_SOURCE};\n'
    body=between(probe,'use std::fs;', 'fn wire(')
    body+="""
    #[test] fn compile_motion_fixture() {
    let harness=include_bytes!(concat!(env!("WINDOWS_WORK"),"/fixtures/main.swift"));
    """
    body+=between(probe,'    let tmp = tempfile::tempdir()', '    let owned_sim;')
    body=body.replace('    fs::write(&wire_swift, exact_scene::MOTION_SWIFT).expect("write MotionWire.swift");','''
    let plan=contract::compile(MOTION_APP_SOURCE).unwrap();
    let mut paths=Vec::new();
    assert!(motion::select(&plan,false,false,false,&mut paths).unwrap());
    motion::emit_wire_sources(tmp.path(),false,false,true,&mut paths).unwrap();
    assert_eq!(paths[3],wire_swift);
    assert_eq!(fs::read(&wire_swift).unwrap(),exact_scene::MOTION_SWIFT.as_bytes());
''')
    body=body.replace('repo_root().join("apple/motion/MotionHost.swift")','paths[1].clone()')
    body=body.replace('repo_root().join("apple/motion/MotionKeyframes.swift")','paths[2].clone()')
    body=body.replace('repo_root()\n                .join("apple/motion/KeyframeTracks.swift")','paths[0]')
    assert 'paths[0]' in body and 'motion::emit_wire_sources' in body
    code+=body+'assert!(bin.is_file());\n} }\n'
    code+='mod edge_fixture {\n'+between(scroll,'use exact_apple_tool::build','fn compile_contract')
    code+=between(scroll,'const STUB_C:', 'struct EphemeralSimulator')
    code+=between(scroll,'fn compile_real_session_probe','#[test]')
    code+='#[test] fn compile_scroll_fixtures() {\n'+between(scroll,'    let tmp = tempfile::tempdir().expect("tempdir");\n    let prod_host','    let sim = EphemeralSimulator')
    code+='assert!(prod_bin.is_file() && broken_bin.is_file());\n} }\n'
    original=between(code,'    let broken_src = host_src.replacen(', '    assert_ne!(')
    code=code.replace(original,'    let broken_src=include_str!(concat!(env!("WINDOWS_WORK"),"/host-fixtures/edge/BrokenScrollEdgeHost.swift"));\n')
    code=code.replace(r'app_src.replacen("@main\n", "", 1)','include_bytes!(concat!(env!("WINDOWS_WORK"),"/host-fixtures/edge/AppNoMain.swift"))')
    assert '.replacen(' not in code
    assert 'simctl' not in code and 'Simulator::' not in code
    target=tests/'windows_compile.rs'
    assert not target.exists()
    target.write_text(code)
    try:
        return i.suite('linked','compile_probes','exact-apple-tool',['--test','windows_compile'])
    finally:
        target.unlink()
