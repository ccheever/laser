"""Install generated binding and replace production bodies only in scratch."""
from pathlib import Path
import os
here=Path(__file__).resolve().parent
reference=Path(os.environ['RUST_TREE'])
dest=Path(os.environ['TMPDIR'])/'integrated'
src=dest/'game/core/src'
lib=src/'lib.rs'
adapter=lib.read_text()
# Use the same archive for Tree and Views. Shared Data and Store
# exports appear exactly once.
assert adapter.startswith((reference/'game/core/src/lib.rs').read_text())
adapter=adapter.replace('name = "tree"', 'name = "combined"').replace('env!("TREE_ABI")','env!("VIEWS_ABI")')
lib.write_text(adapter+"""
#[doc(hidden)]
pub mod views_word;
#[allow(unsafe_code, unused_imports, dead_code)]
mod reading {
    #[link(name = "reading", kind = "static")]
    extern "C" {}
    include!(concat!(env!("TMPDIR"), "/reading-tracked.rs"));
}
#[allow(unsafe_code, unused_imports, dead_code)]
mod pending {
    #[link(name = "pending", kind = "static")]
    extern "C" {}
    include!(concat!(env!("TMPDIR"), "/pending-tracked.rs"));
}
#[allow(unsafe_code, unused_imports, dead_code)]
mod directory {
    #[link(name = "directory", kind = "static")]
    extern "C" {}
    include!(concat!(env!("TMPDIR"), "/directory-tracked.rs"));
}
#[allow(unsafe_code, unused_imports, dead_code)]
mod layer {
    #[link(name = "layer", kind = "static")]
    extern "C" {}
    include!(concat!(env!("TMPDIR"), "/layer-tracked.rs"));
}
#[allow(unsafe_code, unused_imports, dead_code)]
mod scene {
    #[link(name = "scene", kind = "static")]
    extern "C" {}
    include!(concat!(env!("TMPDIR"), "/scene-tracked.rs"));
}
#[allow(unsafe_code, unused_imports, dead_code)]
mod snapshot {
    #[link(name = "snapshot", kind = "static")]
    extern "C" {}
    include!(concat!(env!("TMPDIR"), "/snapshot-tracked.rs"));
}
#[doc(hidden)]
pub mod kv {
    pub use crate::tree_abi::*;
    include!(env!("VIEWS_TRACK"));
    #[cfg(debug_assertions)]
    pub fn presented(sim: &crate::Sim) -> u64 { sim.presented().0 }
}
""")

def replace(text,start,end,body):
    i=text.index(start)
    j=text.index(end,i+len(start))
    return text[:i]+body+text[j:]

def method(text,signature,file):
    i=text.index('{',text.index(signature))+1
    j=text.index('\n    }',i)
    return text[:i]+'\n'+(here/file).read_text()+text[j:]

def sub(text,a,b):
    assert text.count(a)==1,a
    return text.replace(a,b)

(src/'views_word.rs').write_text((here/'token.rs').read_text())
with (src/'looks.rs').open('a') as f:
    f.write('\n'+(here/'layer.rs').read_text())
    f.write('\n'+(here/'reading.rs').read_text())
    f.write("\n"+(here/"difference.rs").read_text())
looks=src/'looks.rs'
s=method(looks.read_text(),'pub fn ordered_ordinal(', 'ordinal.rs')
s=sub(s,"#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]\npub enum Owner","#[derive(Clone, Debug)]\npub enum Owner")
s=sub(s,"key: Rc<[u8]>,","key: ViewsKey,")
s=s.replace("key: Rc::from([]),","key: ViewsKey::from(&[][..]),")
looks.write_text(s+"\n"+(here/"pieces.rs").read_text())
scopes=src/"present/scopes.rs"
s=sub(scopes.read_text(),"key: self.writer.as_bytes().into(),","key: crate::looks::ViewsKey::capture(scope,self.writer.as_bytes()),")
s=sub(s,"&**key == self.writer.as_bytes()","*key == crate::looks::ViewsKey::capture(scope,self.writer.as_bytes())")
scopes.write_text(s)
with (src/'sim.rs').open('a') as f:
    f.write("""
impl Sim {
    #[doc(hidden)]
    pub fn views_bind(&mut self, view: fn(&Read, &mut ViewTick)) {
        self.calls.view = view;
        self.calls.present = Self::views_scene_present;
    }
}
""")
from borrow import install
install(dest/'game',here)
p=src/'around.rs'
p.write_text(method(p.read_text(),'pub fn advance_around(', 'around.rs'))
# Lend only the raw revision and stale flag. Frames supplies the K decision.
p=src/'present.rs'
p.write_text(p.read_text()+'''
#[cfg(debug_assertions)]
impl Scopes {
    pub(crate) fn views_revision(&self) -> u64 { self.since.0 }
}
''')
p=src/'sim/presentation.rs'
s=method(p.read_text(),'pub fn copy_audit(', 'audit.rs')
s=replace(s,'    pub fn present(', "    /// Runs the game's `view`", (here/'present.rs').read_text())
s=replace(s,"    /// Runs the game's `view`","    /// The looks `present` declared.",(here/'visit.rs').read_text())
s=sub(s,'self.scopes.since()', 'crate::Revision(crate::kv::gc_sim_presented(self.scopes.stale, self.scopes.views_revision()).unwrap())')
p.write_text(s)
p=src/'view.rs'
s=method(p.read_text(),'pub fn validate(', 'lens.rs')
s=sub(s,'(points * self.scale + 0.5) as u32','crate::kv::gc_views_pixels(points,self.scale).unwrap()')
s=sub(s,'linear_scene: Option<SceneCheck>,','linear_scene: bool,')
s=sub(s,'type SceneCheck = fn(bool, fn() -> !);','''
const ANCHOR_BYTES: usize = 65536;
#[derive(Default)]
struct AnchorPage {
    state: crate::kv::GcViewsPage,
    table: Vec<crate::kv::GcViewsAnchorRow>,
    names: Vec<u8>,
}
''')
s=replace(s,'        self.linear_scene = Some(', '        self\n    }', '        self.linear_scene=true;\n')
s=sub(s,'self.linear_scene.is_some()', 'self.linear_scene')
s=sub(s,'if let Some(check) = self.linear_scene {\n            check(supported, refuse);',
      'if !crate::kv::gc_views_scene(self.linear_scene,supported).unwrap(){refuse();')
s=sub(s,'pub fn id(&self) -> ViewId {\n        self.id','pub fn id(&self) -> ViewId {\n        ViewId(crate::kv::gc_views_identity_slot(self.id.0).unwrap())')
s=sub(s,'anchors: Vec<(String, Rect)>,','anchors: Vec<AnchorPage>,')
s=method(s,'pub fn with_anchor(', 'anchors.rs')
s=method(s,'pub fn anchor(', 'lookup.rs')
s=sub(s,'if from.save() != to.save() {','''let source=from.save();
        let target=to.save();
        // Lend bounded ranges, including any unmatched tail. K checks
        // both byte equality and length for every pair.
        let mut a=source.chunks(65536);
        let mut b=target.chunks(65536);
        let same=loop {
            let pair=(a.next(),b.next());
            if !crate::kv::gc_views_same_save(pair.0.unwrap_or_default(),pair.1.unwrap_or_default()).unwrap() {
                break false;
            }
            if pair.0.is_none() { break true; }
        };
        if !same {''')
for dim,a,b in [('width','left','right'),('height','top','bottom')]:
    s=sub(s,f'(s.{dim} - i.{a} - i.{b}).max(0.0)',f'crate::kv::gc_views_extent(s.{dim},i.{a},i.{b}).unwrap()')
# A generated K record holds all three clocks and the pending cut.
s=sub(s,'    published: Option<Tick>,\n    configured: Option<Tick>,','''    clock: crate::kv::GcViewsTimeline,
    key: crate::kv::GcViewsKey,
    slot: ViewsSlot,
    key_anchor: crate::kv::GcAnchorRevision,''')
s=sub(s,'    moving: bool,\n    tick: Option<Tick>,\n    lifetime: Option<Lifetime>,\n    cut: bool,','    lifetime: Option<Lifetime>,')
s=sub(s,'type ReframeKey = (Size, Rect, f32, Revision, Settings, Option<AnchorRevision>);','')
s=replace(s,'#[derive(Clone)]\nstruct AnchorRevision(', 'trait RigSlot:', (here/'slot.rs').read_text()+'\n')
s=sub(s,'anchor_revision: Option<AnchorRevision>,','anchor_revision: crate::kv::GcAnchorRevision,')
s=sub(s,'            rig.cut();',"""            if self.kept.slot.0.kind==0 {
                rig.cut();
            } else {
                let slot=&mut self.kept.slot.0;
                assert!(crate::kv::gc_rigslot_cut(slot).unwrap());
                let (_,position,_)=crate::views_word::closed::project(rig.any()).unwrap();
                *position=f32::from_bits(slot.position);
            }""")
s=sub(s,'        self.view.kept.rig = None;', '        self.view.kept.slot=ViewsSlot::default();\n        self.view.kept.rig = None;')
s=sub(s,'        kept.rig.as_mut().unwrap().any().downcast_mut().unwrap()',"""        let raw=kept.rig.as_mut().unwrap().any();
        if let Some((kind,_,_))=crate::views_word::closed::project(raw) {
            assert!(crate::kv::gc_rigslot_install(&mut kept.slot.0,kind).unwrap());
        } else if kept.slot.0.kind!=0 {
            kept.slot=ViewsSlot::default();
        }
        raw.downcast_mut().unwrap()""")
s=sub(s,'    fn reframe_key(&mut self) -> &mut Option<ReframeKey>;','')
s=sub(s,'struct StoredRig<T>(T, Option<ReframeKey>);','struct StoredRig<T>(T);')
s=replace(s,'    fn reframe_key(&mut self)', '    fn any(&mut self)', '')
s=sub(s,'impl KeptView {','''impl KeptView {
    fn forget_projection(&mut self, cut: bool) {
        if crate::kv::gc_views_live_forget(&mut self.clock,cut).unwrap() {
            self.camera=None;
            self.before=None;
        }
        self.shot=None;
        self.key_anchor=Default::default();
    }
''')
s=replace(s,'        if !unchecked {\n            if kept.id', '        #[cfg(all(test, debug_assertions))]\n        if self.fault == Some(tests::Fault::UnstampedPutBack)', '''
        match crate::kv::gc_views_live_restore(&mut kept.clock,kept.id.0,self.id.0,
            kept.lifetime.as_ref()==Some(sim.lifetime()),unchecked,sim.tick().0).unwrap(){
            0=>(),
            1=>return Err("view mismatch: use this view's keep"),
            2=>return Err("history mismatch: use a keep from this simulation's history"),
            3=>return Err("future keep: use this view's keep at or before the world's tick"),
            _=>unreachable!(),
        }
''')
s=replace(s,'        if self.lifetime.as_ref() != Some(from.lifetime())','        let source=from.save();', '''
        #[cfg(all(test, debug_assertions))]
        let unchecked=self.unchecked_transfer;
        #[cfg(not(all(test, debug_assertions)))]
        let unchecked=false;
        match crate::kv::gc_views_live_transfer(&self.clock,self.lifetime.as_ref()==Some(from.lifetime()),
            self.generation.as_ref()==Some(&from.presentation),unchecked,from.tick().0).unwrap(){
            0=>(),
            2=>return Err("history mismatch: transfer a keep from the source simulation"),
            4=>return Err("boundary mismatch: keep the view at the source simulation's current boundary"),
            _=>unreachable!(),
        }
''')
s=replace(s,'        self.kept.camera = None;', '    }\n    #[cfg(all(test, debug_assertions))]\n    pub(crate) fn seeded', '        self.kept.forget_projection(true);\n')
s=sub(s,'self.kept.moving\n','self.kept.clock.moving\n')
s=sub(s,'self.kept.configured.is_some()', 'self.kept.clock.configured')
s=s.replace('kept.configured = None;', 'kept.clock.configured = false;')
s=sub(s,'self.kept.tick = None;', 'self.kept.clock.stepped = false;')
s=sub(s,"        self.kept = kept;", "        self.reading=None;\n        self.kept = kept;")
s=sub(s,"        self.kept.lifetime = Some(sim.lifetime().clone());","        self.reading=None;\n        self.kept.lifetime = Some(sim.lifetime().clone());")
s=sub(s,'if self.kept.lifetime.as_ref() == Some(sim.lifetime()) && !stale {','''let action=crate::kv::gc_views_attachment(self.kept.lifetime.as_ref()==Some(sim.lifetime()),stale,ready).unwrap();
        if action!=2 {''')
s=sub(s,'return !ready;','return action==1;')
s=replace(s,'        let key = (\n            at.size,','            let shot = rig.step(read, &at);',(here/'key.rs').read_text())
s=sub(s,'            shot\n        };\n        self.validate_camera','            shot\n        }, _=>unreachable!() };\n        self.validate_camera')
s=sub(s,'        if collapsed {','        if clock.collapsed {')
s=replace(s,'        *self.kept.rig.as_mut().unwrap().reframe_key()', '        self.kept.shot = Some(shot);','''        self.kept.clock=clock;
        self.kept.key=key;
        self.kept.key_anchor=self.anchor_revision.clone();
''')
s=replace(s,'        let same_tick = self.kept.published', '    }\n    pub(crate) fn step_rig','''
        #[cfg(all(test, debug_assertions))]
        let repeat=self.fault==Some(tests::Fault::RepeatHand) && self.kept.camera==Some(shot.camera);
        #[cfg(not(all(test, debug_assertions)))]
        let repeat=false;
        match crate::kv::gc_views_live_show(&mut self.kept.clock,tick.0,shot.moving,shot.cut,repeat).unwrap(){
            0=>self.kept.before=None,1=>(),2=>self.kept.before=self.kept.camera,
            _=>unreachable!(),
        }
        self.kept.camera=Some(shot.camera);
''')
s=replace(s,'        if let Some(camera) = camera {','        self.view.kept.configured = Some(read.tick());','''
        match crate::kv::gc_views_live_finish(&mut self.view.kept.clock,read.tick().0,camera.is_some(),shot.is_some(),self.view.kept.rig.is_some()).unwrap(){
            1=>self.view.show(Shot::new(camera.unwrap(),self.cut,false),read.tick()),
            2=>self.view.show(shot.unwrap(),read.tick()),
            3=>(),
            0=>{
                self.view.kept.camera=None;
                self.view.kept.before=None;
            }
            _=>unreachable!(),
        }
''')
s=sub(s,"if !kept.rig.as_mut().is_some_and(|r| r.any().is::<T>()) {","""let install=crate::kv::gc_views_live_install(&mut kept.clock,kept.rig.is_some(),
            kept.rig.as_mut().is_some_and(|r|r.any().is::<T>())).unwrap();
        if install!=0 {""")
s=sub(s,'self.view.kept.configured = Some(read.tick());','')
s=sub(s,'kept.cut |= kept.rig.is_some();','')
s=sub(s,'kept.cut = true;', 'kept.clock.cut = true;')
s=sub(s,'StoredRig(make(), None)', 'StoredRig(make())')
s=sub(s,'kept.tick = None;\n            kept.shot = None;', 'kept.forget_projection(false);')
s=sub(s,'self.view.kept.tick = None;\n        self.view.kept.shot = None;', 'self.view.kept.forget_projection(false);')
s=sub(s,"self.ordered.wrapping_add(1)","crate::kv::gc_views_ordinal(self.ordered).unwrap()")
s=sub(s,"std::mem::replace(&mut self.unfinished, true) && !keeps","crate::kv::gc_views_recover(std::mem::replace(&mut self.unfinished,true),keeps).unwrap()")
s=sub(s,'    looks: Looks,','    looks: Looks,\n    reading: Option<crate::reading::host::Session>,\n    layer: Option<crate::layer::host::Session>,\n    scene: Option<crate::scene::host::Session>,\n    codec: Option<crate::looks::ViewsScalar>,')
s=sub(s,'            self.rows.clear();','            self.rows.clear();\n            self.layer=None; self.reading=None;')
s=replace(s,'        let mut delta = Delta::default();','\n    }\n}', '''
        self.looks.begin(Vec::new());
        let layer=self.layer.get_or_insert_with(|| {
            let mut layer=crate::layer::host::Session::new(1).unwrap();
            layer.create(0).unwrap();
            layer
        });
        let (keys,report,births)=self.looks.views_replace(layer,self.codec.as_ref(),&self.rows,run.rows);
        let session=self.reading.get_or_insert_with(|| {
            let mut session=crate::reading::host::Session::new(1).unwrap();
            session.create(0).unwrap();
            session
        });
        self.looks.views_read(session,self.id.0,self.kept.clock.configuration,
            &mut self.kept.camera,&mut self.kept.before,self.codec.as_ref(),births);
        self.rows=keys;
        self.unfinished=false;
        report''')
s=sub(s,'{Delta, Looks, Owner, RowKey}', '{Looks, Owner, RowKey}')
s=sub(s,'{Lifetime, Read, Revision, Settings, Sim, Tick}', '{Lifetime, Read, Settings, Sim, Tick}')
assert s.split('mod reframing_tests {')[1]==p.read_text().split('mod reframing_tests {')[1]
p.write_text(s+'\n'+(here/'scene.rs').read_text())
import held
held.install(src,here,sub,replace)
for file in (dest/'game').rglob('*.rs'):
    if 'tests' in file.parts or file.name.endswith('_tests.rs'):
        assert file.read_bytes()==(reference/file.relative_to(dest)).read_bytes()
