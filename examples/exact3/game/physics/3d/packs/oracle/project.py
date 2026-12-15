"""Leave the Rust layout, test modules and independent shadow intact."""
from pathlib import Path

faults=dict(anchors="[V::ZERO;4]",prepare_four="false",fill="()",warm="()",refresh="()",
            capture="false",bounce="()",bears_load="false",writeback="()",record_pushes="()",
            four_point_pack="false",solve="0",kernel="0")

faults.update(same="0",reach="[0.;2]",bits="Vec::new()")

def install(src,skip=False):
    path=src/"solver/lanes.rs"
    text=path.read_text()
    layout = "use super::*;\npub(crate) use exact_game_physics_core::lanes::L;\nuse exact_game_physics_core::lanes::*;\n"
    layout += text[text.index("#[derive"):text.index("impl Add for W")]
    layout += "impl W {\n"+text[text.index("    fn lane("):text.index("    #[inline(always)]\n    fn dot(")]+"}\n"
    layout += text[text.index("/// A pair stage point"):text.index("impl Pack {")]
    tests=text[text.index("#[cfg(test)]\nuse solve::kernel;"):]
    # Use the same field projections as the scalar checks, keeping Rust
    # scalar bodies in the reference path of the original lane tests.
    row=Path("rows/oracle/adapter/row.rs").read_text()
    shared=row[row.index("use group_bridge"):row.index("fn put(")]
    shared+=row[row.index("fn point("):row.index("fn write_points(")]
    shared+=row[row.index("fn limits("):row.index("    fn access(")]
    shared+=row[row.index("    fn header("):row.index("    fn write(")]+"}\n"
    adapter=Path(__file__).with_name("adapter").joinpath("pack.rs").read_text()
    checker=Path(__file__).with_name("adapter").joinpath("check.rs").read_text()
    adapter+="\n// checker boundary\n"+checker
    if skip:
        for label,value in faults.items():
            i=adapter.index("{",adapter.index("fn "+label+("<" if label=="kernel" else "(")))+1
            seed='if std::env::var("P3_FAULT").as_deref()==Ok("'+label+'"){return '+value+';}'
            adapter=adapter[:i]+seed+adapter[i:]
    adapter,checker=adapter.split("// checker boundary\n")
    check=path.parent/"lanes/check.rs"
    body=check.read_text()
    check.write_text("use super::*;\n"+checker+body[body.index("/// The batched walk"):body.index("/// An approach")]+body[body.index("/// Lane `k`"):])
    path.write_text("\n".join((layout,shared,adapter,tests)))

suites=[
    ("unit","3d",["--lib","--","--include-ignored","--test-threads=1","solver::lanes::tests::"]),
    ("hulls","hulls",["--","--test-threads=1"])]
