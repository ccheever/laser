"""Copy the reference in scratch. Bind Rust types to the K-generated schema."""
from pathlib import Path
import os, re, shutil

d=Path(os.environ["D"])
r=Path(os.environ["R"])
overlay=d/"integration"
def skip_outputs(directory, names):
    return [name for name in names if name in {".git", "target"} or
            Path(directory) / name == Path(os.environ["CARGO_TARGET_DIR"])]

shutil.copytree(r, overlay, ignore=skip_outputs, dirs_exist_ok=True)
root=overlay/"svg-parse"
here=Path(__file__).parent
for f in here.glob("*.rs"):
    shutil.copyfile(f,root/f.name if f.name=="build.rs" else root/"src"/f.name)
source=(r/"svg-parse/src/lib.rs").read_text()
(root/"src/lib.rs").write_text(source+'\nmod constants { include!(concat!(env!("D"),"/constants.rs")); }\n#[allow(dead_code,unused_imports)] mod k { include!(concat!(env!("D"),"/abi/svg.rs")); }\n')
assert (root/"tests/path_bounds_and_paint.rs").read_bytes()==(r/"svg-parse/tests/path_bounds_and_paint.rs").read_bytes()

schema=Path("generated.lsrk").read_text()
with (root/"src/ids.rs").open("w") as out:
    print("use crate::k;",file=out)
    for name,prefix,repr,ty,method in [("NodeType","NODE","u8","u8","from_wire"),("PropId","PROP","u16","u16","from_wire"),("StyleId","STYLE","u8","u32","from_bit")]:
        variants=re.findall(rf"const SVG_{prefix}_(\w+): u32=(\d+)",schema)
        assert variants
        print(f"#[repr({repr})] #[derive(Debug,Clone,Copy,PartialEq,Eq,Hash,PartialOrd,Ord)] pub enum {name} {{",file=out)
        for key,val in variants:
            print(f"{key}={val},",file=out)
        print(f"}} impl {name} {{pub fn {method}(n:{ty})->Option<Self>{{let id=k::svg_{prefix.lower()}(n as u32).unwrap();",file=out)
        print("if id==u32::MAX{return None} Some(match id {",file=out)
        for key,val in variants:
            print(f"{val}=>Self::{key},",file=out)
        print('_=>unreachable!()})}}',file=out)
    roles=re.search(r'SVG_ROLES: Slice\[u8\]=b"([^"]+)"',schema)[1].rstrip("|").split("|")
    print("pub const COLOR_ROLES:&[&str]=&[",",".join(f'"{r}"' for r in roles),"];",file=out)
    print("""impl NodeType {
    pub fn is_svg_element(self)->bool{k::svg_element(self as u32).unwrap()}
    pub fn svg_tag(self)->Option<&'static str>{
        let mut dst=[0;16];
        let n=k::svg_tag(self as u32,&mut dst).unwrap();
        match &dst[..n as usize] { b""=>None,""",file=out)
    for tag in sorted(set(re.findall(r'text: b"(\w+)"',Path("ids.lsrk").read_text()))):
        print(f'b"{tag}"=>Some("{tag}"),',file=out)
    print('_=>unreachable!()}}}',file=out)
