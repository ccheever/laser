"""Install generated binding and replace production bodies only in scratch."""
from pathlib import Path
import os, shutil
here=Path(__file__).resolve().parent
reference=Path(os.environ['RUST_TREE'])
dest=Path(os.environ['TMPDIR'])/'integrated'
shutil.copytree(reference,dest,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
src=dest/'game/core/src'
with (src/'lib.rs').open('a') as f:
    f.write('''
#[allow(unsafe_code, unused_imports, dead_code)]
mod kv {
    #[link(name="views", kind="static")]
    extern "C" {}
    include!(env!("VIEWS_ABI"));
}
''')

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

p=src/'around.rs'
p.write_text(method(p.read_text(),'pub fn advance_around(', 'around.rs'))
p=src/'sim/presentation.rs'
s=method(p.read_text(),'pub fn copy_audit(', 'audit.rs')
s=replace(s,'    pub fn present(', "    /// Runs the game's `view`", (here/'present.rs').read_text())
s=sub(s,"self.run_view(view, settings, true)","self.run_view(view, settings, crate::kv::gc_views_run_mode(false,true).unwrap()==2)")
s=sub(s,"if view.attach(self) {","if crate::kv::gc_views_run_mode(true,view.attach(self)).unwrap()==1 {")
p.write_text(s)
p=src/'view.rs'
s=method(p.read_text(),'pub fn validate(', 'lens.rs')
s=sub(s,'(points * self.scale + 0.5) as u32','crate::kv::gc_views_pixels(points,self.scale).unwrap()')
s=sub(s,'if !supported {','if !crate::kv::gc_views_scene(true,supported).unwrap() {')
for dim,a,b in [('width','left','right'),('height','top','bottom')]:
    s=sub(s,f'(s.{dim} - i.{a} - i.{b}).max(0.0)',f'crate::kv::gc_views_extent(s.{dim},i.{a},i.{b}).unwrap()')
s=replace(s,'        if !unchecked {\n            if kept.id', '        kept.configured = Some(sim.tick());','''
        if !unchecked {
            let time=|t:Option<Tick>|t.map_or(0,|t|t.0);
            match crate::kv::gc_views_restore(kept.id.0,self.id.0,
                kept.lifetime.as_ref()==Some(sim.lifetime()),time(kept.tick),
                time(kept.published),time(kept.configured),sim.tick().0).unwrap(){
                0=>(),
                1=>return Err("view mismatch: use this view's keep"),
                2=>return Err("history mismatch: use a keep from this simulation's history"),
                3=>return Err("future keep: use this view's keep at or before the world's tick"),
                _=>unreachable!(),
            }
        }
''')
s=replace(s,'        if self.lifetime.as_ref() != Some(from.lifetime())','        if from.save() != to.save()', '''
        #[cfg(all(test, debug_assertions))]
        let unchecked=self.unchecked_transfer;
        #[cfg(not(all(test, debug_assertions)))]
        let unchecked=false;
        match crate::kv::gc_views_transfer(self.lifetime.as_ref()==Some(from.lifetime()),
            unchecked || self.generation.as_ref()==Some(&from.presentation),
            unchecked || self.configured==Some(from.tick())).unwrap(){
            0=>(),
            2=>return Err("history mismatch: transfer a keep from the source simulation"),
            4=>return Err("boundary mismatch: keep the view at the source simulation's current boundary"),
            _=>unreachable!(),
        }
''')
s=sub(s,'if self.kept.lifetime.as_ref() == Some(sim.lifetime()) && !stale {','''let action=crate::kv::gc_views_attachment(self.kept.lifetime.as_ref()==Some(sim.lifetime()),stale,ready).unwrap();
        if action!=2 {''')
s=sub(s,'return !ready;','return action==1;')
s=replace(s,'        let mut shot = if same_tick {','            let shot = rig.step(read, &at);','''
        let action=crate::kv::gc_views_projection(same_tick,collapsed,
            rig.reframe_key().as_ref()==Some(&key),self.kept.shot.is_some()).unwrap();
        let mut shot=match action {
            0=>return None,
            2=>{
                *rig.reframe_key()=Some(key);
                return self.kept.shot.map(held);
            },
            3=>rig.reframe_shot(read,&at,self.kept.shot?),
            1=>{
''')
s=sub(s,'            shot\n        };\n        self.validate_camera','            shot\n        }, _=>unreachable!() };\n        self.validate_camera')
s=replace(s,'        if shot.cut || self.kept.cut {','        self.kept.published = Some(tick);','''
        match crate::kv::gc_views_predecessor(shot.cut,self.kept.cut,same_tick).unwrap(){
            0=>self.kept.before=None,1=>(),2=>self.kept.before=self.kept.camera,
            _=>unreachable!(),
        }
''')
s=replace(s,'        if let Some(camera) = camera {','        self.view.kept.configured = Some(read.tick());','''
        match crate::kv::gc_views_display(camera.is_some(),shot.is_some(),self.view.kept.rig.is_some()).unwrap(){
            1=>self.view.show(Shot::new(camera.unwrap(),self.cut,false),read.tick()),
            2=>self.view.show(shot.unwrap(),read.tick()),
            3=>(),
            0=>{
                self.view.kept.camera=None;
                self.view.kept.before=None;
                self.view.kept.moving=false;
            }
            _=>unreachable!(),
        }
''')
s=sub(s,"if !kept.rig.as_mut().is_some_and(|r| r.any().is::<T>()) {","""let install=crate::kv::gc_views_install(kept.rig.is_some(),
            kept.rig.as_mut().is_some_and(|r|r.any().is::<T>())).unwrap();
        if install!=0 {""")
s=sub(s,"kept.cut |= kept.rig.is_some();","kept.cut |= install==2;")
s=sub(s,"self.ordered.wrapping_add(1)","crate::kv::gc_views_ordinal(self.ordered).unwrap()")
s=sub(s,"std::mem::replace(&mut self.unfinished, true) && !keeps","crate::kv::gc_views_recover(std::mem::replace(&mut self.unfinished,true),keeps).unwrap()")
assert s.split('mod reframing_tests {')[1]==p.read_text().split('mod reframing_tests {')[1]
p.write_text(s)
for file in (dest/'game').rglob('*.rs'):
    if 'tests' in file.parts or file.name.endswith('_tests.rs'):
        assert file.read_bytes()==(reference/file.relative_to(dest)).read_bytes()
