"""Use the crate's serde_json version for the reference, including controls."""
from pathlib import Path
import hashlib,json,os,shutil,subprocess
def compare():
    work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'packages'
    directory=work/'route-probe'
    directory.mkdir(exist_ok=True)
    original=Path(os.environ['RUST_TREE'])/'apple/tool/src/build/native_views/routes.rs'
    source=original.read_text()
    rust=source[source.index('use std::collections'):source.index('#[cfg(all(test')]
    bridge=Path('oracle/adapter/bridge.rs').read_text()
    program=Path('oracle/route_probe.rs').read_text()
    for label,body in [('FRAMES',Path('oracle/adapter/frames.rs').read_text()),
                       ('BRIDGE',bridge[bridge.index('pub(super) fn write'):]),
                       ('SOURCE',rust),('ADAPTER',Path('oracle/adapter/routes.rs').read_text())]:
        assert label in program
        program=program.replace(label,body)
    (directory/'main.rs').write_text(program)
    for ext in ['toml','lock']:
        shutil.copyfile('oracle/route-probe.'+ext,directory/('Cargo.'+ext))
    assert 'name = "serde_json"\nversion = "1.0.157"' in (Path(os.environ['RUST_TREE'])/'Cargo.lock').read_text()
    shutil.copyfile(work/'abi/packages.rs',directory/'packages.rs')
    shutil.copyfile('oracle/adapter/build.rs',directory/'build.rs')
    cmd=['cargo','run','--release','--jobs','1','--offline','--locked','--quiet']
    env=dict(os.environ,AT_WORK=str(work),CARGO_BUILD_JOBS=os.environ['CARGO_BUILD_JOBS'])
    n=int(subprocess.check_output(cmd,env=env,cwd=directory,text=True))
    assert n>=1000000
    out=dict(command=' '.join(cmd),compiler=os.environ['K_PIN'],rust=os.environ['EXACT3_PIN'],
             source_sha256=hashlib.sha256(program.encode()).hexdigest(),
             archive_source_sha256=hashlib.sha256((work/'linked/packages.lsrk').read_bytes()).hexdigest(),
             route_source=n,url_schemes=n)
    Path('route-probe.json').write_text(json.dumps(out,indent=2)+'\n')
    return out
if __name__=='__main__':print(compare())
