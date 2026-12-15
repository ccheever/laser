"""Install the safe bindings in a scratch game workspace. Keep test sources identical."""
from pathlib import Path
import os, shutil, sys

here=Path(__file__).resolve().parent
reference=Path(os.environ["RUST_TREE"])
root=Path.cwd()/"integrated"
game=root/"game"
if not root.exists():
    shutil.copytree(reference,root,symlinks=True)
src=game/"core/src"
original=reference/"game/core/src"

def body(source,signature,impl,indent="    "):
    a=source.index("{",source.index(signature))+1
    b=source.index("\n"+indent+"}",a)
    return source[:a]+"\n"+impl+source[b:]

def between(source,start,end,replacement):
    a=source.index(start)
    b=source.index(end,a)
    return source[:a]+replacement+"\n"+source[b:]

(src/"lib.rs").write_text((original/"lib.rs").read_text()+'''
#[allow(unsafe_code, unused_imports, dead_code)]
mod tree_abi {
    #[link(name = "tree", kind = "static")]
    extern "C" {}
    include!(env!("TREE_ABI"));
}
''')
shutil.copyfile(here/"validate.rs",src/"hier/validate.rs")
h=(original/"hier.rs").read_text()
h=between(h,"/// Changes an entity's links","fn local(",(here/"links.rs").read_text())
h=between(h,"fn ancestors(","/// An entity's world now","")
h=h.replace("detach(w, e);","splice(w,e,None);")
a=(original/"hier/api.rs").read_text()
a=between(a,"#[cfg(debug_assertions)]","use crate::pose", """use super::{bits,entity,after,finite,frame_now,links,splice,HierFault,Links,ParentRefused,ROOT,k};""")
a=body(a,"    fn reparent(",(here/"reparent.rs").read_text())
a=body(a,"pub fn parent(","        entity(k::gc_world_parent(bits(links(self,e).parent),self.alive(e)).unwrap())")
a=body(a,"pub fn children(",'''        let row=links(self,e);
        let cursor=k::gc_world_children(bits(row.first),bits(row.last)).unwrap();
        Children{world:self,front:entity(cursor.front),back:entity(cursor.back)}''')
a=body(a,"pub fn forge_links(",'''        let [parent,prev,next,first,last]=l;
        super::publish(self,e,links(self,e),Links{parent,prev,next,first,last});''')
a=body(a,"pub fn pose_epoch(",'''        self.tree_observe(3,e);
        k::gc_read_pose_epoch(self.world.alive(e),e.index,&self.epochs.at).unwrap()''')
a=body(a,"pub fn epochs_start_over(",'''        self.tree_observe(4,Entity::default());
        k::gc_read_epochs_start_over(since.0,self.epochs.started.0).unwrap()''')
a=a.replace("self.row::<Links>(e);","self.tree_observe(0,e);").replace("self.column::<Links>();","self.tree_observe(1,e);",1).replace("self.column::<Links>();","self.tree_observe(2,e);")
a+="""
impl Read<'_> {
    pub(super) fn tree_observe(&self,op:u32,e:Entity) {
        use crate::read::Dependency;
        let mask=k::gc_tree_dependency(op).unwrap();
        if mask&1!=0 {self.row::<Links>(e);}
        if mask&2!=0 {self.column::<Links>();}
        if mask&4!=0 {self.record(Dependency::Epoch(e.index));}
        if mask&8!=0 {self.record(Dependency::Life(e.index));}
        if mask&16!=0 {self.record(Dependency::Reset);}
        if mask&32!=0 {self.column::<crate::WorldPose>();}
        if mask&64!=0 {self.record(Dependency::Lives);}
    }
}
"""
for method,side,field in [("next","front","next"),("next_back","back","prev")]:
    a=body(a,"    fn "+method+"(",f"""        let near=self.{side}.and_then(|e| links(self.world,e).{field});
        let r=k::gc_tree_{method}(bits(self.front),bits(self.back),bits(near)).unwrap();
        self.front=entity(r.front);
        self.back=entity(r.back);
        entity(r.value)""")
(src/"hier/api.rs").write_text(a)
(src/"hier.rs").write_text(h)
for path in game.rglob("*.rs"):
    if "tests" in path.parts or path.name.endswith("_tests.rs"):
        assert path.read_bytes()==(reference/path.relative_to(root)).read_bytes()
