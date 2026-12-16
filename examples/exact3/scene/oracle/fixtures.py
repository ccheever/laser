"""Extract inputs from the Rust tests, preserving fixture construction and assertions."""
import os
from pathlib import Path
src = Path(os.environ["RUST_TREE"]) / "scene"
reorder = (src / "src/reorder_payload.rs").read_text()
cases = reorder.split("#[test]\n    fn parses_valid_reorder_drop_payloads_and_refuses_malformed()",1)[1]
Path("payload.rs").write_text("fn payload_fixtures() " + cases.rsplit("}",1)[0])
tabs = (src/"tests/unbound_tabs.rs").read_text().split("use exact_scene::*;")[1]
tabs = tabs.replace("#[test]", "").replace("    let mut s = Snapshot", "    capture(&t);\n    let mut s = Snapshot")
Path("tabs.rs").write_text(tabs)

# Compile the original EXGL fixture constructors and Rust test body.
# Only intercept the public calls that carry wire bytes.
exgl = (src / "tests/exgl_wire.rs").read_text()
cases = exgl[exgl.index("fn sample_v3_doc"):exgl.index("#[test]\nfn exgl_kotlin")]
cases = cases.replace("#[test]\nfn exgl_rust_roundtrip_v1_v2_v3_and_malformed_seeds()", "pub fn run()")
Path("exgl_cases.rs").write_text(cases)

# Read field types from the generated declarations, independently of rustc's
# offset_of! answers. Ignore the generated offset and padding constants.
import re
def declarations():
    out = Path(os.environ["CARGO_TARGET_DIR"]) / "release/build"
    path = next(out.glob("**/out/scene-focus-layouts.rs")).with_name("scene.rs")
    with open("layout_decls.rs","w") as f:
        print("fn declaration(row:&str,name:&str)->(&'static str,u32) {match (row,name) {",file=f)
        for file in [path,path.with_name("scene-focus-layouts.rs")]:
            raw=file.read_text()
            for row in re.findall(r'crate::RecordLayout \{ name: "(.*?)"', raw):
                body=raw.split('pub struct '+row+' {')[1].split('}')[0]
                for field,ty in re.findall(r'pub (\w+): (.*?),',body):
                    count="1"
                    if ty.startswith("["): ty,count=ty[1:-1].split("; ")
                    print(f'("{row}","{field}")=>("{ty}",{count}),',file=f)
        print('_=>panic!("missing declaration {row}.{name}")}}',file=f)
if __name__=="__main__" and __import__("sys").argv[1:]==["layout"]: declarations()

# A local Snapshot proxy captures apply and resolve calls. Keep the fixture
# constructors, closures that corrupt revisions, and original assertions.
source=(src/"tests/apply.rs").read_text()
cases=source[source.index("fn tables("):source.index("/// A revision the walked")]
names=re.findall(r"#\[test\]\nfn (\w+)\(",cases)
assert len(names)==11
Path("apply_cases.rs").write_text(cases.replace("#[test]","")+"\nfn run(){\n"+"".join(name+"();\n" for name in names)+"}\n")

tests=(src/"src/tests.rs").read_text()
for codec,case in [("shadow","shadow_wire_codec"),("motion","motion_exka_wire")]:
    body=tests.split("fn "+case,1)[1].split("{",1)[1].split("\n}",1)[0]
    body=body.split(";",1)[1].replace("crate::shadow::","")
    Path(codec+"_cases.rs").write_text("fn run(){"+body+"\n}\n")

# Keep the measured and fault-injection assertions on the original Rust
# implementation. Capture their production inputs through the same ABI.
pairs=(src/"src/row_pairs_tests.rs").read_text()
names=re.findall(r"#\[test\]\nfn (\w+)\(",pairs)
assert len(names)==8
pairs=pairs[pairs.index("fn node_item("):].replace("#[test]","").replace("crate::row_pairs::collect_indexed","capture_indexed")
Path("pair_cases.rs").write_text(pairs+"\nfn run(){\n"+"".join(name+"();\n" for name in names)+"}\n")
Path("private_pairs.rs").write_text('#[path="'+str(src/'src/row_pairs.rs')+'"] mod private_pairs;\n')

tier=(src/"tests/tier.rs").read_text()
names=re.findall(r"#\[test\]\nfn (\w+)\(",tier)
assert len(names)==7
tier=tier[tier.index("fn at_least("):].replace("#[test]","")
tier=tier.replace("s.tier(node, host)", "capture_tier(s,node,host)").replace("snap.tier(1, ","capture_tier(&snap,1, ")
tier=tier.replace("r.raising()", "capture_scope(r)").replace("rev.raising()", "capture_scope(&rev)")
Path("tier_cases.rs").write_text(tier+"\nfn run(){\n"+"".join(name+"();\n" for name in names)+"}\n")

import json
table=json.loads((src/"tables/scene.json").read_text())
native=[list(table["native_commands"])]
for trait in ["capitalization","content","keyboard","returnkey"]:
    native.append([token for group in table["field_traits"][trait] for token in group[0].split(" ")])
Path("traits.rs").write_text("&["+",".join("&"+json.dumps(words) for words in native)+"]")

# Compile vector_build.rs with the exact two helpers it calls from build.rs.
build=(src/"build.rs").read_text()
Path("vectors.rs").write_text('#[path="'+str(src/'vector_build.rs')+'"] mod vector_build;\n'+
    build[build.index("pub(crate) struct Runtime"):build.index("#[cfg(test)]\npub(crate) fn selected_android")]+
    build[build.index("fn omit_images("):build.index("fn scene_colours(")])

# Compile the original private selection methods on a transparent local
# wrapper. The underlying entry, its constructor and stack() are stock.
revision=(src/"src/revision.rs").read_text()
Path("orders.rs").write_text(revision[revision.index("fn len32("):revision.index("#[cfg(test)]\n#[test]\nfn dimensions_entry")])

# Use the fixture bodies verbatim except for namespacing, test markers
# and probes of the two removed keys (private to pixel_grid.rs).
grid=(src/"src/pixel_grid_tests.rs").read_text()
names=re.findall(r"#\[test\]\nfn (\w+)\(",grid)
assert len(names)==3
factory=(src/"src/apply_tests.rs").read_text().split("pub(super) fn node_item",1)[1].split("\n}",1)[0]
grid=grid[grid.index("fn tree"):].replace("#[test]","").replace("g.origins.contains_key","g.contains_key")
Path("grid_cases.rs").write_text("fn node_item"+factory+"\n}\n"+grid+"\nfn fixtures(){\n"+"".join(name+"();\n" for name in names)+"}\n")
pixel=(src/"src/pixel_grid.rs").read_text()
Path("grid_private.rs").write_text(pixel[pixel.index("use super::"):])

layout=build[build.index("macro_rules! w"):build.index("/// A table's spelling")]
for function in ["list","s","stored","rust_type"]:
    a=build.index("fn "+function+"(")
    layout+=build[a:build.index("\n}",a)+2]+"\n"
Path("emitter.rs").write_text(layout+'#[path="'+str(src/'codegen_layout.rs')+'"] mod codegen_layout;\n')

# Preserve the stock tests. Observe the walk via its public API. The
# fixture that injects invalid flags also records the mutated revision.
walk=source[source.index("fn a_walk_the_snapshot_refuses"):source.index("#[test]\nfn refresh_is_append")]
walk=walk.replace("Producer::new(1, 1).unwrap()", "WalkRecorder::new()")
Path("walk_case.rs").write_text(walk)
refresh=source[source.index("fn tables("):source.index("#[test]\nfn a_child_replaced")]
refresh+=source[source.index("fn refresh_flags_outside"):]
refresh=refresh.replace("    consumer.apply(&first).unwrap();","    capture_refresh(&first, true);\n    consumer.apply(&first).unwrap();").replace("    mutate(&mut change);","    mutate(&mut change);\n    capture_refresh(&change, false);")
Path("refresh_cases.rs").write_text(refresh)
cat=source[source.index("fn refresh_is_append"):source.index("#[cfg(exact_native)]\n#[test]\nfn refresh_flags")]
cat=cat.replace('include_str!("../tables/scene.json")','include_str!(concat!(env!("RUST_TREE"),"/scene/tables/scene.json"))')
cat=cat.replace("                        for name in [","                        observe(tables, [images,native,admission,vectors,tier2_text],&with_refresh,&without_refresh);\n                        for name in [")
Path("refresh_index.rs").write_text(cat)

Path("generators.rs").write_text("".join(
    '#[path="'+str(src/("codegen_"+name+".rs"))+'"] mod '+name+';\n'
    for name in ("exgl","shadow","motion")))

Path("native_emitter.rs").write_text(build[build.index("macro_rules! w"):build.index("/// The stored fields")]+
    build[build.index("/// A "+chr(96)+"#[repr(u32)]"):build.index("fn rust_type(")]+
    '#[path="'+str(src/'native_build.rs')+'"] mod native_build;\n')

# The recorder exposes the original private ordered relation without
# reconstructing its keys or duplicating the update algorithm.
Path("entry_oracle.rs").write_text((src/"src/entry_index.rs").read_text().replace("//!", "//")+"""
impl EntryIndex {
    pub fn words(&self) -> Vec<u64> {
        self.0.iter().flat_map(|k| [k.0,k.1,k.2]).collect()
    }
}
""")

# Compare decoded records, with every f32 serialized by its bit pattern.
oracle=Path(__file__).parent
wire=(oracle/"wire.rs").read_text()
doc=(oracle/"exgl.rs").read_text()
Path("pack.rs").write_text(doc[doc.index("fn document("):doc.index("fn decode_raw(")]+
                          wire[wire.index("fn layers("):wire.index("fn encode_bytes(")]+
                          wire[wire.index("fn easing("):wire.index("type Pair=")])

# Compile the original snapshot methods against a carrier with only their
# actual dependencies. Observe apply_inner at the pre-decode boundary.
snapshot=(src/"src/snapshot.rs").read_text()
def region(first,last):
    a=snapshot.index(first)
    return snapshot[a:snapshot.index(last,a)]
prefix=region("        let (h, held, whole)", "        let (roots, items, rows)")
draw=region("    pub fn advance_drawing(", "    /// Covered content roots")
follow=region("fn check_header(", "#[cfg(test)]")
Path("publication-ref.rs").write_text("""
impl Probe {
    fn before_decode(&mut self, r:&Revision, mask:&mut u64, empty:&mut bool)->Refusal {
"""+prefix.replace("        if empty_delta {","        *mask=removal_mask;\n        *empty=empty_delta;\n        if empty_delta {")+
    "        Ok(())\n    }\n"+draw+"}\n"+follow)
