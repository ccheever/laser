"""Rebuild only the Rust type surface and FFI in a disposable workspace."""
import os, re, shutil
from pathlib import Path
w=Path(os.environ["W"])
r=Path(os.environ["R"])
d=Path(__file__).resolve().parent
overlay=w/"overlay"
overlay.mkdir(exist_ok=True)
for tree in ["game","gpu","android","apple"]:
    if not (overlay/tree).exists():
        shutil.copytree(r.parent/tree,overlay/tree,symlinks=True)
shutil.copyfile(r.parent/"rust-toolchain.toml",overlay/"rust-toolchain.toml")
dest=overlay/"game/input/src"
src=r/"input/src"
for p in dest.glob("*.rs"):
    if p.name!="validation_tests.rs": p.unlink()
assert (dest/"validation_tests.rs").read_bytes()==(src/"validation_tests.rs").read_bytes()
for p in d.glob("*.rs"): shutil.copy(p,dest)
shutil.copy(w/"abi/input.rs",dest/"k.rs")
def lines(file,a,b):
    return "".join((src/(file+".rs")).read_text().splitlines(keepends=True)[a-1:b])
# Data declarations, foreign type derives and borrowed literal spellings.
decl=lines("control",4,34)+lines("control",79,86)+lines("control",198,231)
decl+=lines("bindings",15,23)+lines("bindings",59,67)+lines("bindings",143,148)
decl+=lines("hub",27,35)+lines("hub",47,65)+lines("errors",5,10)
table=lines("control",128,144)
for g,(name,group) in enumerate(zip(["GamepadButton","PointerButton","GamepadAxis","AxisSource","Wheel"],["buttons","pointers","axes","sources","wheel"])):
    row=next(l for l in table.splitlines() if l.strip().startswith(group+":"))
    fields=re.findall(r'(\w+) = "([^"]+)"',row)
    labels=','.join(x for x,y in fields)
    decl+=f"""
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord,Hash,exact_game_core::Data)]
pub enum {name} {{ {labels} }}
impl {name} {{
    pub const ALL:&'static [Self]=&[{','.join('Self::'+x for x,y in fields)}];
    pub fn as_str(self)->&'static str{{NAMES[k::gi_member({g},self as u32).unwrap() as usize]}}
    pub fn parse(s:&str)->Option<Self>{{
        let c=k::gi_parse_control(s.as_bytes()).unwrap();
        Self::ALL.get(k::gi_ordinal({g},c).unwrap() as usize).copied()
    }}
}}
"""
controls=(d.parent.parent/"control.lsrk").read_text()
all_names=re.search('GI_ALL: Slice\\[u8\\]=b"([^"]+)"',controls)[1]
names=all_names.split()
names=names[:135]+names[138:]+names[135:138]
assert len(names)==150
decl+='const NAMES:[&str;150]=['+','.join('"'+n+'"' for n in names)+'];\n'
decl+='impl Control {pub const ALL:&\'static str="'+all_names+'";}\n'
(dest/"surface.rs").write_text(decl)

