"""Inject one early return into the generated bindings for each trial."""
from pathlib import Path
import re
src=Path(__file__).parent
files=list((src/"adapter").glob("*.rs"))
names=sorted({n for f in files for n in re.findall(r"syntax_ffi::(cs_\w+)",f.read_text())})
assert len(names)>=17
abi=Path("ffi/abi/syntax.rs").read_text()
for i,name in enumerate(names,1):
    pat=rf"(?m)^(pub fn {name}\([^\n]* -> Result<[^\n]*\{{)$"
    guard=f'\n    if crate::OMIT.load(std::sync::atomic::Ordering::Relaxed)=={i} {{ eprintln!("omitted {name}"); return Ok(Default::default()); }}'
    abi,n=re.subn(pat,lambda m:m[1]+guard,abi)
    assert n==1,(name,n)
abi+="""
pub static OMIT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
"""
Path("skip.rs").write_text(abi)
Path("skips.txt").write_text("".join(f"{i} {name}\n" for i,name in enumerate(names,1)))
