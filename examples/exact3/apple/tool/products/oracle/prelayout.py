"""Exercise the fixture compiler without acquiring an unowned device."""
import os, platform, subprocess
from pathlib import Path

def compile_pair(work,tree,run):
    if platform.system()!='Darwin': return {'skipped':'requires the simulator SDK'}
    src=tree/'apple/tool/tests/origin_prelayout_parked.rs'
    harness=src.read_text().split('struct SimulatorLease')[0]
    harness+='''
fn main() {
    let original=fs::read_to_string(repo_root().join("apple/swift/OriginStartup.swift")).unwrap();
    let app=if std::env::args().nth(1).unwrap()=="seed" {
        let edit=original.replacen("exact_session_free(pending)","_ = pending",1);
        assert_ne!(edit,original);
        edit
    } else { original };
    compile_simulator_binary(Path::new("."),&app);
}
'''
    (work/'prelayout.rs').write_text(harness)
    run(['rustc','--edition=2021','prelayout.rs'],environment=dict(os.environ,CARGO_MANIFEST_DIR=str(tree/'apple/tool')))
    result={}
    for name in ['original','seed']:
        folder=work/name
        folder.mkdir(exist_ok=True)
        cmd=['../prelayout',name]
        p=subprocess.run(cmd,cwd=folder,text=True,capture_output=True,
            env=dict(os.environ,CLANG_MODULE_CACHE_PATH=str(work/'modules'),SWIFT_MODULECACHE_PATH=str(work/'modules')))
        result[name]=dict(command=' '.join(cmd),exit=p.returncode,output=p.stderr.replace(str(work),'$WORK')[:2000])
    return result
