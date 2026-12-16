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
h=h.replace("use std::iter::successors;", "")
h=between(h,"/// Changes an entity's links","fn local(",(here/"links.rs").read_text())
h=between(h,"fn ancestors(","/// An entity's world now","")
h=h.replace("detach(w, e);","splice(w,e,None);")
# K writes the saved bytes of each Links row (gc_tree_encode). The derive
# stays on a private mirror of the same name and fields, which keeps the
# Cursor-planned decode, skip, shape and about in Rust (row partial).
h=h.replace('''#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Data)]
#[data(name = "exact.links")]
pub(crate) struct Links {''','''#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Links {''',1)
h=h.replace("/// An entity the hierarchy places:",'''#[derive(Clone, Copy, Default, Data)]
#[data(name = "exact.links")]
struct LinksWire {
    parent: Option<Entity>,
    prev: Option<Entity>,
    next: Option<Entity>,
    first: Option<Entity>,
    last: Option<Entity>,
}

impl crate::data::Data for Links {
    fn encode(&self, w: &mut crate::data::Writer) {
        let mut row=[0u8;45];
        let n=k::gc_tree_encode(bits(self.parent),bits(self.prev),bits(self.next),bits(self.first),bits(self.last),presence(*self),&mut row).unwrap();
        w.raw(&row[..n as usize]);
    }
    fn decode(r: &mut crate::data::Reader) -> Result<Self, crate::data::DecodeError> {
        <LinksWire as crate::data::Data>::decode(r).map(|l| Links{parent:l.parent,prev:l.prev,next:l.next,first:l.first,last:l.last})
    }
    fn shape() -> crate::data::Shape {
        <LinksWire as crate::data::Data>::shape()
    }
    fn skip(r: &mut crate::data::Reader) -> Result<(), crate::data::DecodeError> {
        <LinksWire as crate::data::Data>::skip(r)
    }
    fn about() -> crate::data::About {
        <LinksWire as crate::data::Data>::about()
    }
}

impl crate::data::Named for Links {
    const NAME: &'static str = <LinksWire as crate::data::Named>::NAME;
}

impl crate::data::SavedField for Links {
    const INLINE: bool = <LinksWire as crate::data::SavedField>::INLINE;
}

/// An entity the hierarchy places:''',1)
assert "struct LinksWire" in h and "Eq, Data)]\n#[data(name = \"exact.links\")]\npub(crate) struct Links" not in h
a=(original/"hier/api.rs").read_text()
a=between(a,"#[cfg(debug_assertions)]","use crate::pose", """use super::{bits,opt,some,after,frame_now,links,splice,HierFault,Links,ParentRefused,ROOT,k};""")
a=body(a,"    fn reparent(",(here/"reparent.rs").read_text())
a=body(a,"pub fn parent(",'''        let up=links(self,e).parent;
        let r=k::gc_world_parent(bits(up),up.is_some(),self.alive(e)).unwrap();
        opt(r.value,r.some)''')
a=body(a,"pub fn children(",'''        let row=links(self,e);
        let cursor=k::gc_world_children(bits(row.first),bits(row.last),some(row.first)|some(row.last)<<1).unwrap();
        Children{world:self,front:opt(cursor.front,cursor.some),back:opt(cursor.back,cursor.some>>1)}''')
a=body(a,"pub fn forge_links(",'''        let [parent,prev,next,first,last]=l;
        super::publish(self,e,links(self,e),Links{parent,prev,next,first,last});''')
a=body(a,"pub fn pose_epoch(",'''        self.tree_observe(3,e);
        let s=k::gc_read_epoch_slot(self.world.alive(e),e.index,self.epochs.at.len() as u64).unwrap();
        let i=s.at as usize;
        k::gc_read_pose_epoch(if s.some!=0 {&self.epochs.at[i..i+1]} else {&[]}).unwrap()''')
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
        let r=k::gc_tree_{method}(bits(self.front),bits(self.back),bits(near),some(self.front)|some(self.back)<<1|some(near)<<2).unwrap();
        self.front=opt(r.front,r.some);
        self.back=opt(r.back,r.some>>1);
        opt(r.value,r.some>>2)""")
c=(here/"copy.rs").read_text()
orig_copy=(original/"hier/copy.rs").read_text()
c+=orig_copy[orig_copy.index("impl World {"):]
c=c.replace("super::local(self, e)?;", "entity(k::gc_world_pose_now(super::local(self,e).is_some(),bits(Some(e))).unwrap())?;")
c=c.replace("self.column::<WorldPose>();\n        self.record(crate::read::Dependency::Lives);","self.tree_observe(5,Entity::default());")
c=body(c,"pub fn poses_marked(", """        self.tree_observe(5,Entity::default());
        let store = &self.world.store;
        let mut marked = store.marked_presence::<WorldPose>(since);
        std::iter::from_fn(move || {
            let next=marked.next();
            let (index,present)=next.unwrap_or_default();
            let q=k::gc_tree_presence(next.is_some(),index,present).unwrap();
            if q.request==0 {return None;}
            let r=k::gc_read_poses_marked(bits(store.at(q.index)),q.present!=0).unwrap();
            Some((entity(r.entity),r.present!=0))
        })""")
(src/"hier/copy.rs").write_text(c)
h=between(h,"/// What is known above", "pub(super) fn links", (here/"roots.rs").read_text())
h=h.replace("sort: crate::data::SortScratch,","sort: SortLoans,")
h=between(h,"/// The step after a tick","/// Every parented entity",(here/"step.rs").read_text())
h=body(h,"pub fn start_over(","""        let r=k::gc_tree_start_over(self.serial,flags(hier)).unwrap();
        if r.clear!=0 {self.at.clear();}
        self.serial=r.serial;
        self.started=at;""")
h=body(h,"fn set(&mut self, e: Entity, serial: u32)","""        let s=k::gc_tree_epoch_slot(e.index,self.at.len() as u64).unwrap();
        if s.some!=0 {
            self.at.resize(s.len as usize,0);
            let i=s.at as usize;
            assert!(k::gc_tree_epoch(&mut self.at[i..i+1],serial).unwrap());
        }""")
h=body(h,"pub(crate) fn fault(","        k::gc_tree_fault(flags(self),_fault as u32).unwrap()")
h=body(h,"pub fn inject(","        self.faults.set(k::gc_tree_inject(flags(self),fault as u32).unwrap());")
h=body(h,"pub fn resume(","""        let sizes=k::gc_tree_resume().unwrap();
        self.reparented.truncate(sizes.moved as usize);
        self.breaks.get_mut().truncate(sizes.breaks as usize);""")
h=body(h,"fn write(w:", """    let mask=k::gc_tree_write(parented,frame.is_some(),frame.is_some_and(|f| f.matrix.is_some()),
        !parented && w.store.own_has::<WorldPose>(e),!parented && w.store.own_has::<WorldMatrix>(e),flags(&w.hier)).unwrap();
    if mask&1!=0 {w.store.remove::<WorldPose>(e);}
    if mask&2!=0 {w.store.insert(e,WorldPose(frame.unwrap().pose));}
    if mask&4!=0 {w.store.remove::<WorldMatrix>(e);}
    if mask&8!=0 {w.store.insert(e,WorldMatrix(frame.unwrap().matrix.unwrap().columns()));}""","")
h=between(h,"/// Every parented entity","impl Rebuild for WorldPose","")
h=h.replace("rebuild(w, true);","tree_restore(w, 0);").replace("rebuild(w, false);","tree_restore(w, 1);")
i=h.index("impl Rebuild for InHierarchy")
h=h[:i]+body(h[i:],"fn rebuild(", "        tree_restore(w, 2);")
h=h[:h.index("/// The roots of the subtrees")]
h=body(h,"fn frame_now(", """    chain.clear();
    let mut current=Some(e);
    let mut frame=ROOT;
    let mut total=0;
    loop {
        let q=k::gc_tree_chain(current.is_some(),u32::try_from(chain.len()).expect("tree count exceeds u32"),total).unwrap();
        match q.op {
            0=>return frame,
            1=>{
                let x=current.unwrap();
                chain.push(x);
                total=u32::try_from(chain.len()).expect("tree count exceeds u32");
                current=links(w,x).parent;
            }
            2=>{
                let x=chain[q.at as usize];
                chain.truncate(q.at as usize);
                frame=frame.child(local(w,x),&w.hier,q.mode!=0);
            }
            _=>unreachable!(),
        }
    }""","")
h=body(h,"pub fn work(&self)", """        #[cfg(debug_assertions)]
        return k::gc_tree_charge(&self.work.get().packed(),&[0;8],true).unwrap().into();
        #[cfg(not(debug_assertions))]
        k::gc_tree_reset().unwrap().into()""")
shutil.copyfile(here/"frames.rs",src/"hier/affine.rs")
h=h.replace("use affine::{finite, Frame, ROOT};","use affine::{Frame, ROOT};")
h=h.replace("path: Vec<(Entity, Frame)>,","path: FrameLoans,").replace("path: &mut Vec<(Entity, Frame)>,","path: &mut FrameLoans,")
h=body(h,"fn walk(",'''    let mut depth=0;
    for x in std::iter::once(root).chain(w.descendants(root)) {
        let parent=links(w,x).parent;
        let next=loop {
            let n=k::gc_tree_walk(&mut path.0,depth,bits(Some(x)),bits(parent)).unwrap();
            if n>0 {break n;}
            let cap=k::gc_tree_grow(u32::try_from(path.0.len()).expect("tree count exceeds u32"),1).unwrap();
            assert_ne!(cap,0);
            path.0.resize(cap as usize,0);
        };
        depth=next;
        path.1.truncate(depth as usize-1);
        let pose=local(w,x);
        let f=path.1.last().copied().unwrap_or(above).child(pose,&w.hier,parent.is_none());
        out.push((x,pose.map(|_|f),parent.is_some()));
        path.1.push(f);
    }''',"")
h+="\n#[derive(Default)]\nstruct FrameLoans(Vec<u64>,Vec<Frame>);\n"

h=body(h,"fn count(&self,",'''        #[cfg(debug_assertions)]
        {
            let mut delta=HierWork::default();
            _count(&mut delta);
            let work=k::gc_tree_charge(&self.work.get().packed(), &delta.packed(), true).unwrap();
            self.work.set(work.into());
        }''')
h=body(h,"pub fn reset(&self)",'''        #[cfg(debug_assertions)]
        self.work.set(k::gc_tree_reset().unwrap().into());''')
h+='''
impl HierWork {
    #[cfg(debug_assertions)]
    fn packed(self)->[u64;8] {
        [self.compositions,self.ancestors,self.broken,self.checked,
            self.searches,self.merged,self.placed,self.memo]
    }
}
impl From<k::GcHierWork> for HierWork {
    fn from(w:k::GcHierWork)->Self {
        Self{compositions:w.compositions,ancestors:w.ancestors,broken:w.broken,checked:w.checked,
            searches:w.searches,merged:w.merged,placed:w.placed,memo:w.memo}
    }
}
'''
h=body(h,"impl fmt::Display for ParentRefused",'''    fn fmt(&self, f:&mut fmt::Formatter<'_>)->fmt::Result {
        match *self {
            Self::Dead(e)=>message(f,1,Some(e),None),
            Self::ItsOwnParent(e)=>message(f,2,Some(e),None),
            Self::Cycle{child,parent}=>message(f,3,Some(child),Some(parent)),
            Self::Singular{parent}=>message(f,4,None,Some(parent)),
            Self::NotFinite{child}=>message(f,5,Some(child),None),
        }''')
h=body(h,"impl fmt::Display for LinkRule",'''    fn fmt(&self, f:&mut fmt::Formatter<'_>)->fmt::Result {
        match *self {
            Self::Dead(e)=>message(f,6,Some(e),None),
            Self::NotReciprocal=>message(f,7,None,None),
            Self::NotAnEnd=>message(f,8,None,None),
            Self::NotInItsParentsList=>message(f,9,None,None),
            Self::Cycle=>message(f,10,None,None),
        }''')
(src/"hier.rs").write_text(h)
(src/"hier/api.rs").write_text(a)
for path in game.rglob("*.rs"):
    if "tests" in path.parts or path.name.endswith("_tests.rs"):
        assert path.read_bytes()==(reference/path.relative_to(root)).read_bytes()
