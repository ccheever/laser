"""Record a call only after the native symbol returns a successful status."""
import os, re, shutil
from pathlib import Path
from prepare import work,src

def start(abi):
    trace=work/"called"
    if trace.exists():
        shutil.rmtree(trace)
    trace.mkdir()
    os.environ["IBX_CALL_LOG"]=str(trace)
    code=(abi/"ibx.rs").read_text()
    def wrapper(m):
        return m[0]+'''
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let root=std::path::PathBuf::from(std::env::var_os("IBX_CALL_LOG").unwrap());
        std::fs::write(root.join("'''+m[1]+'''"), b"").unwrap();
    });'''
    logged,count=re.subn(r'let st = unsafe \{ laser_(ibx_\w+)\([^\n]+\n    LaserError::from_status\(st\)\?;',wrapper,code)
    assert count and count==len(re.findall(r"^pub fn ibx_",code,re.M))
    (abi/"observed.rs").write_text(logged)
    lib=src/"lib.rs"
    lib.write_text(lib.read_text().replace(str(abi/"ibx.rs"),str(abi/"observed.rs")))
    return trace

def check(trace):
    required={}
    for row in Path("oracle/calls.tsv").read_text().splitlines():
        f,keys=row.split("\t")
        required[f]=set(keys.split())
    observed={f.name for f in trace.iterdir()}
    missing={name:sorted(keys-observed) for name,keys in required.items() if keys-observed}
    if missing:
        raise RuntimeError(f"missing runtime K calls {missing}")
    return sorted(observed)
