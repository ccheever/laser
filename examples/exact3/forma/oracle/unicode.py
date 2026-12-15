"""Compare both the snapshot and the scanner with the pinned Rust tables."""
from pathlib import Path
import check as core

def verify():
    dest = core.work / "unicode"
    dest.mkdir(exist_ok=True, parents=True)
    core.run("rustc", "--edition=2021", "oracle/unicode.rs", "-o", dest / "rust-white")
    points = [int(x) for x in core.run(dest / "rust-white").splitlines()]
    count = points.pop()
    assert count == 0x110000 - 2048
    assert points == sorted(set(points)) and points
    base = Path("oracle/previous/004/text.lsrk").read_text()
    part = base[base.index("pub fn base_whitespace"):].split("\n\n")[0]
    part = part.replace("base_whitespace(", "forma_previous_white(")
    check = """
pub fn main() -> u32:
    var n: u32=0
    for i in 0..<0x110000:
        if i>=0xd800 and i<=0xdfff: continue
        let white=forma_white(i)
        if forma_previous_white(i)!=white: return i+1
        if white:
            n+=1
            if n>COUNT or POINTS.read_u32_le(4*(n-1))!=i: return i+1
    if n!=COUNT: return 0xffffffff
    return 0
""".replace("    ", "\t").replace("COUNT",str(len(points))).replace("POINTS","FORMA_WHITE_POINTS")
    path = dest / "scan.lsrk"
    data = core.blob("WHITE_POINTS", b"".join(x.to_bytes(4,"little") for x in points))
    core.write(path, core.library()+"\n"+part+"\n"+data+check)
    assert core.run(core.laser,"run",path,"--entry","main","--release").strip()=="0"
    core.stage["whitespace"] = {"scalars":count,"matched":len(points),"snapshots":["004","006"]}
