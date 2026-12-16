"""Reject a fallback even if the public curves API continues to call K."""
import re

def check_readers(src):
    if (src/"interpolation.rs").read_text().strip():
        raise RuntimeError("Rust interpolation module still present")
    code=(src/"clip.rs").read_text()
    if re.search(r'\binterpolated\s*!',code):
        raise RuntimeError("Rust interpolation macro still called")
    for name,call in {
        "value_at":"read(c.kind,c.keys.len(),|i|c.keys[i],pos,seeded)",
        "value_from":"read(kind,len,key,pos,seeded)",
        "blend":"weighted(kind,values,seeded)",
    }.items():
        bodies=re.findall(r"\bfn\s+"+name+r"\s*\([^{}]*\)\s*->[^{}]*\{([^{}]*)\}",code)
        if len(bodies)!=1 or "".join(bodies[0].split())!="crate::curves::"+call+".unwrap()":
            raise RuntimeError("expected a direct K reader in clip::"+name)
