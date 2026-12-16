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

# The joined library. slots.lsrk is the separately built view index owner;
# oracle/slots.py replays it and the integrated suites call it.
def local():
    return sorted(Path(f) for f in Path('join').read_text().split() if '/' not in f)

def inventory(calls):
    files=[p for p in local() if p.name!='types.lsrk']
    exports={str(p):set(re.findall(r'@export_abi\npub fn (gs_\w+)',p.read_text())) for p in files}
    assert calls<=set.union(*exports.values())
    return {p:dict(observed=sorted(names&calls),unobserved=sorted(names-calls))
            for p,names in exports.items()}

def validate(abi, tests):
    """Audit every local body. Static reachability alone earns no ABI hit."""
    def calls(source):
        return set(re.findall(r'\b(gs_\w+)\s*\(',source))
    graph={}
    for path in local():
        for body in re.split(r'(?m)(?=^(?:pub )?fn )',path.read_text())[1:]:
            name,=calls(body.splitlines()[0])
            assert name not in graph
            graph[name]=calls(body)-{name}
    def reachable(roots):
        names=set(roots)
        while True:
            more=names|set().union(*(graph.get(n,set()) for n in names))
            if more==names:
                return names
            names=more
    assert set(graph)<=reachable(calls(tests)), sorted(set(graph)-reachable(calls(tests)))
    direct={n for row in abi.values() for n in row['observed']}
    assert inventory(direct)==abi
    nested=reachable(direct)-direct
    remaining=set(graph)-direct-nested
    # gs_pixels is only a vector/benchmark convenience. Production calls
    # gs_size, gs_side and gs_within separately to preserve error order.
    assert remaining=={'gs_pixels'}, sorted(remaining)
    return dict(local_bodies=len(graph),direct_abi=len(direct),
                nested_candidates=sorted(nested),replay_only=sorted(remaining))
