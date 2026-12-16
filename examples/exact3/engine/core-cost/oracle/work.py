"""Mirror the two packages in scratch. Reuse the pinned lock subset from engine/cost."""
from pathlib import Path
import os, re, sys
root=Path(os.environ["RUST_TREE"]).resolve()
work=Path(os.environ["CC_WORK"])/sys.argv[1]
def write(p,b):
    p.parent.mkdir(parents=True,exist_ok=True)
    if not p.exists() or p.read_bytes()!=b: p.write_bytes(b)
def install(p,t): write(t,p.read_bytes())
install(Path("oracle/Cargo.lock"),work/"Cargo.lock")
write(work/"Cargo.toml",re.sub(r'members = \[.*?\]','members = ["engine/cost","engine/core-cost"]',(root/"Cargo.toml").read_text(),flags=re.S).encode())
for d in ["apps","tools","engine/core-link"]:
    link=work/d
    link.parent.mkdir(parents=True,exist_ok=True)
    if link.is_symlink() and link.resolve()!=(root/d).resolve():link.unlink()
    if not link.exists():link.symlink_to(root/d)
for name in ["engine/cost","engine/core-cost"]:
    for p in (root/name).rglob("*"):
        if not p.is_file():continue
        dst=work/p.relative_to(root)
        if p.name=="Cargo.toml":
            write(dst,re.sub(r'path = "(?!\.\./cost")([^"]+)"',lambda m:'path = "'+str((p.parent/m[1]).resolve())+'"',p.read_text()).encode())
        else: install(p,dst)
crate=work/"engine/core-cost"
install(Path("oracle/vectors.rs"),crate/"examples/cc_vectors.rs")
install(Path("oracle/edges.rs"),crate/"examples/cc_edges.rs")
install(Path("oracle/facts.rs"),crate/"examples/cc_facts.rs")
install(Path("oracle/capture.rs"),crate/"tests/cc_capture.rs")
if sys.argv[1]=="adapter":
    for p in Path("oracle/adapter").rglob("*.rs"):
        install(p,crate/p.relative_to("oracle/adapter"))
for p in (root/"engine/core-cost/tests").rglob("*.rs"):
    assert p.read_bytes()==(work/p.relative_to(root)).read_bytes()
# A separate instrumented observer. Cargo test still runs every original file unchanged.
t=(root/"engine/core-cost/tests/judge.rs").read_text()
names=re.findall(r'#\[test\]\s+fn (\w+)\(',t)
observer=t.replace('#[test]','')+'\n'+Path('oracle/harvest.rs').read_text()+'\nfn main(){\n'+''.join(n+'();\n' for n in names)+'}\n'
write(crate/'examples/cc_harvest.rs',observer.encode())
# The schedule's exact match arms run against an action recorder.
t=(root/'engine/core-cost/src/notes.rs').read_text()
trace='use exact_engine_api::*; use exact_core_cost::notes::{Answer,list};\n'+t[t.index('const ONE:'):t.index('/// The class of the core')]+Path("oracle/trace.rs").read_text()
write(crate/'examples/cc_trace.rs',trace.encode())
if sys.platform!='darwin':
    # Additional functional probe, separate from the unmodified suite.
    text=(root/"engine/core-cost/tests/classes.rs").read_text()
    write(crate/'tests/cc_portable.rs',text.replace('#![cfg(target_os = "macos")]','').encode())
# Keep the release-only footprint command intact. Replay its actual child
# operations separately, with no assertion about physical footprint on Linux.
t=(root/'engine/core-cost/tests/peak.rs').read_text()
cells=t[t.index('use exact_core_cost::drive'):t.index('/// The child\'s peak footprint')]
write(crate/'examples/cc_cells.rs', (cells+Path('oracle/cells.rs').read_text()).encode())
if sys.platform!='darwin':
    # Preserve the original guards in the actual suite. The probes only
    # run tests that require no macOS readings, plus the timed profile.
    for name in ('deciding','product'):
        text=(root/f'engine/core-cost/tests/{name}.rs').read_text()
        text=re.sub(r'^#!?\[cfg\(target_os = "macos"\)\]\n','',text,flags=re.M)
        write(crate/f'tests/cc_{name}.rs',text.encode())
