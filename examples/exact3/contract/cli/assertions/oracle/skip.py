"""Inject an early return into exactly one generated Rust binding at a time."""
from pathlib import Path
import re

def instrument(work):
    names=[]
    def point(m):
        names.append(m[1])
        return m[0]+f'''
    if crate::SKIP.load(std::sync::atomic::Ordering::Relaxed)=={len(names)} {{
        eprintln!("early return {m[1]}");
        return Ok(Default::default());
    }}
'''
    source=(work/'abi/assertions.rs').read_text()
    edited=re.sub(r'^pub fn (cli?_\w+)\([^\n]*?\{',point,source,flags=re.M)
    assert names and len(names)==len(set(names))
    (work/'negative.rs').write_text(edited)
    return names
