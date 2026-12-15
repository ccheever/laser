"""Trace native bridge entry, without changing the Rust tests or the K library."""
from pathlib import Path
import re

def instrument(bindings, dest):
    # stderr().write_all bypasses libtest's println capture. Static bytes,
    # once per wrapper per process. No action in a benchmark build.
    def trace(m):
        return m[0]+'''
    static SEEN: std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
    if !SEEN.swap(true, std::sync::atomic::Ordering::Relaxed) {
        let _=std::io::Write::write_all(&mut std::io::stderr(), b"\\nSESSION_K_CALL '''+m[1]+'''\\n");
    }
'''
    code=bindings.read_text()
    code,n=re.subn(r'(?m)^pub fn (gs_\w+)\([^\n]*\{',trace,code)
    assert n and n==code.count('pub fn gs_')
    dest.write_text(code)

def record(output,found):
    found.update(re.findall(r'SESSION_K_CALL (gs_\w+)',output))
    return re.sub(r'\nSESSION_K_CALL gs_\w+\n','',output)

def inventory(calls):
    files=sorted(p for p in Path('.').glob('*.lsrk') if p.name!='types.lsrk')
    exports={str(p):set(re.findall(r'@export_abi\npub fn (gs_\w+)',p.read_text())) for p in files}
    assert calls<=set.union(*exports.values())
    return {p:dict(observed=sorted(names&calls),unobserved=sorted(names-calls))
            for p,names in exports.items()}
