from pathlib import Path
import os, re, shutil
here=Path(__file__).resolve().parent

def install(src,registry,entries):
    path=src/'animate_clock.rs'
    s=path.read_text()
    path.write_text(s[:s.index('impl ClockPair {')]+(here/'clock.rs').read_text()+'\n'+s[s.index('#[cfg(test)]'):])
    shutil.copyfile(here/'palette.rs',src/'palette_bytes.rs')
    shutil.copyfile(here/'upload.rs',src/'animate_upload.rs')
    shutil.copyfile(here/'draw.rs',src/'animate_draw.rs')
    path=src/'animate.rs'
    s=path.read_text().replace('dirty: Vec<usize>','dirty: Vec<u32>').replace('queued != i','queued as usize != i')
    s=s.replace('staged: Vec<u8>,','staged: Vec<u8>, words: Vec<u32>,').replace('staged: Vec::new(),','staged: Vec::new(), words: Vec::new(),')
    s=s[:s.index('        let matrix_bytes = instances')]+"""
        let reserve=g3_native::g3_animation_build(instances,models_count,vertices,rows,false).unwrap();
        if reserve.status!=0 {return Err("A-animate-capacity");}
    """+s[s.index('        let mut first = 0;'):]
    s=s.replace('4 + first as usize * 20','reserve.remaining as usize')
    s=s[:s.index('    fn dirty(')]+"""
    fn dirty(&mut self,i:usize){
        for view in &mut self.views {upload::mark(view,i,&self.instances);}
    }
    """+s[s.index('    fn pair('):]
    s=s.replace('use exact_game_asset::skeleton::{compose, Matrix};','use exact_game_asset::skeleton::Matrix;')
    s=s.replace('use exact_game_clips_indexed::{sample_nodes, InPlay};','')
    s=s.replace('scratch: Vec<Pose>,','scratch: Scratch,').replace('scratch: Vec::new(),','scratch: Scratch::default(),')
    s=s.replace('record: Option<OwnedAnimatedModel>,','record: Option<OwnedAnimatedModel>, spans: [u32;15],')
    s=s.replace('record: None,','record: None, spans: [0;15],')
    s=s[:s.index('        let mut entries = [None; 3];')]+"""
        let mut keys=[0u64;9];
        let mut len=0;
        for (n,entry) in clocks.at(fraction).enumerate(){
            keys[len..len+3].copy_from_slice(&[instance.paired[side][n] as u64,entry.position,entry.weight.to_bits() as u64]);
            len+=3;
        }
        let result=self.scratch.sample(record,&self.models[instance.model].spans,&keys[..len],&mut instance.rows);
    """+s[s.index('        if result.is_err() {'):]
    s=s[:s.index('        if model.node_count() + model.joint_count() > self.stride')]+"""
        let mut spans=[0;15];
        match g3_native::g3_animation_open(owner.bytes(),self.stride,&mut spans).unwrap() {
            0=>{},838=>return Err(Refused::Bound),_=>return Err(Refused::Field)
        }
        let mut rest=vec![Matrix::IDENTITY;(model.node_count()+model.joint_count()) as usize];
        self.scratch.sample(&owner,&spans,&[],&mut rest)?;
        self.models[i].spans=spans;
    """+s[s.index('        for p in 0..model.geometry.counts()[2] {'):]
    s+='\n'+(here/'pose.rs').read_text()
    s=s[:s.index('    fn pair(')]+(here/'rig.rs').read_text()+s[s.index('    fn evaluate('):]
    s=s[:s.index('        let playing = instance.error')]+"""
        let playing=g3_native::g3_animation_playing(self.models[instance.model].record.is_some(),instance.clips.is_some_and(|c|c.active()),instance.error[0].is_some() as u32,instance.error[1].is_some() as u32).unwrap();
    """+s[s.index('        self.active(i, playing);'):]
    s=s[:s.index('        let (mut clocks, mut fraction, mut side)')]+"""
        let input=clips.at(phase);
        let old=instance.sampled.unwrap_or_default();
        let plan=g3_native::g3_animation_evaluate(
            self.models[instance.model].record.is_some(),input.2 as u32,phase.to_bits(),clips.sample_flags(),
            instance.error[0].is_some() as u32,instance.error[1].is_some() as u32,instance.revision,
            instance.sampled.is_some(),old.0,old.1).unwrap();
        assert_eq!(plan.remaining as u32,clips.phase_key(if plan.completed==1 {1.} else {phase}));
        if plan.detail==0 {return;}
        let (clocks,fraction,side)=if plan.completed==input.2 as u64 {input}else{clips.at(1.)};
        let key=(instance.revision,plan.remaining as u32);
        let record=self.models[instance.model].record.as_ref().unwrap();
        let model=record.view();
        if plan.detail==1 {
    """+s[s.index('            instance.rows.clone_from(&self.models[instance.model].rest);'):]
    s=s[:s.index('        for p in 0..model.geometry.counts()[2] {')]+"""
        let mut nodes=vec![0;model.node_count() as usize];
        let bound=g3_native::g3_animation_bind(owner.bytes(),&spans,self.models[i].weights,self.draw_stride,&mut nodes,&mut self.weights).unwrap();
        if bound.status!=0 {return Err(Refused::Index);}
        nodes.truncate(bound.detail as usize);
        self.models[i].nodes=nodes;
        self.draw_stride=bound.completed as u32;
    """+s[s.index('        self.staged.resize('):]
    s=s[:s.index('        let geometry =')]+"""
        let geometry=bound.remaining as usize;
    """+s[s.index('        let bytes = owner.bytes()[40..40 + geometry]'):]
    s=s[:s.index('        let model = owner.view();',s.index('    fn material('))]+"""
        let m=&self.models[i];
        assert_eq!(g3_native::g3_animation_material(owner.bytes(),&m.spans,&m.nodes,part as u32,m.weights,bytes).unwrap(),0);
    }
    """+s[s.index('    fn register('):]
    s=s.replace('free: Vec<usize>','free: Vec<u32>').replace('playing: Vec<usize>','playing: Vec<u64>, play_index: k::G3PlayingSlots').replace('playing: Vec::new(),','playing: Vec::new(), play_index: k::g3_playing_new().unwrap(),')
    s=s.replace('deadlines: Vec<(Option<ViewId>, usize)>','deadlines: Vec<u64>').replace('refused: std::collections::BTreeMap<(Option<ViewId>, Owner), (crate::ModelLook, PayloadId)>','refused: Pending')
    s=s[:s.index('    fn active(')]+s[s.index('    fn dirty('):]
    s=s[:s.index('    fn defer(')]+(here/'owner.rs').read_text()+s[s.index('    fn frame('):]
    s=s[:s.index('    fn until(')]+"""
    fn until(&self,view:ViewId)->Option<Tick>{
        let dirty=self.views.iter().any(|v|v.id==view && !v.dirty.is_empty());
        k::g3_animation_until(view.0,dirty,&self.deadlines).unwrap().then_some(Tick(u64::MAX))
    }
    fn forget(&mut self,view:ViewId) {
        let n=self.view_index(view);
        if n<self.views.len(){self.views.remove(n);}
    }
    """+s[s.index('    fn report('):]
    s=s[:s.index('        r.frame_buffer(')]+"""
        let reg=k::g3_animation_registration(self.capacity,self.models.len() as u32,self.stride,self.weights.len() as u32).unwrap();
        assert_eq!(reg.status,0);
        r.frame_buffer((reg.detail & 65535) as _,reg.completed,exact_gpu_device::Stages::Vertex);
        r.frame_buffer((reg.detail >> 16) as _,reg.remaining,exact_gpu_device::Stages::Vertex);
    }
    """+s[s.index('    fn pipeline('):]
    s=s.replace('if p.vertex == "model_vertex" {','if k::g3_animation_pipeline(p.vertex.as_bytes(),false,false).unwrap()&1!=0 {')
    s=s[:s.index('        if self\n            .models',s.index('    fn pick('))]+"""
        let ready=self.models.binary_search_by_key(&handle,|m|m.handle).is_ok_and(|i|self.models[i].record.is_some());
        let mapped=self.pipelines.iter().find(|p|p.0==original);
        if k::g3_animation_pipeline(&[],ready,mapped.is_some()).unwrap()&2!=0 {mapped.unwrap().1} else {original}
    }
    """+s[s.index('    #[cfg(not(exact_baked_shaders))]',s.index('    fn pick(')):]
    s+='\n'+(here/'tables.rs').read_text()
    s=s.replace('models: Vec<Model>,','models: Vec<Model>, handles: Vec<u64>,')
    s=s.replace('let models = assets','let models:Vec<Model> = assets')
    s=s.replace('            models,\n            instances:', '            handles:models.iter().map(|m|m.handle).collect(), models,\n            instances:')
    s=s.replace('self\n            .models\n            .binary_search_by_key(&handle, |m| m.handle)','self.index(handle)')
    s=s.replace('self.models.binary_search_by_key(&h,|m|m.handle)','self.index(h)')
    s=s.replace('self.models.binary_search_by_key(&handle,|m|m.handle)','self.index(handle)')
    s=s.replace('if bytes[5] == 1 {','''let plan=k::g3_animation_bake(&bytes,self.models[i].weights,self.capacity,self.models.len() as u32,self.draw_stride,self.weight_revision).unwrap();
        if plan.status==838 {return Err(Refused::Bound);}
        if plan.detail==1 {''')
    # Ask K for each affected slot, including arrivals before any owner.
    for width in (12,8):
        pad=' '*width
        start=s.index(pad+'for n in 0..self.instances.len() {')
        end=s.index('\n'+pad+'}',start)+width+2
        s=s[:start]+pad+'self.notify(i);'+s[end:]
    s=s.replace('self.staged.resize(\n            (self.capacity as usize + self.models.len()) * self.draw_stride as usize * 48,','''let publish=k::g3_animation_bake(owner.bytes(),self.models[i].weights,self.capacity,self.models.len() as u32,self.draw_stride,self.weight_revision).unwrap();
        assert_eq!(publish.status,0);
        self.staged.resize(publish.completed as usize,''')
    s=s.replace('self.weight_revision.wrapping_add(1)','publish.remaining')
    s=s.replace('if instance.clips.as_mut().is_some_and(|c| c.turn(tick)) {','''let update=k::g3_animation_invalidate(instance.revision,false,instance.clips.as_mut().is_some_and(|c|c.turn(tick)),false).unwrap();
        if update.detail&2!=0 {''').replace('instance.revision.wrapping_add(1)','update.completed')
    s=s.replace('(node < model.node_count()).then(|| instance.rows[node as usize])','''let row=k::g3_animation_node(node,model.node_count(),true).unwrap();
        (row!=u32::MAX).then(||instance.rows[row as usize])''')
    s=s.replace('self.work.composed += u64::from(model.joint_count());\n            self.work.nodes += u64::from(model.node_count());',"""let q=k::g3_animation_work(0,0,model.joint_count().into(),model.node_count(),false,false,false).unwrap();
            assert!(k::g3_motion_note(&mut self.book,0,q.completed,q.remaining).unwrap());""")
    # A single generated row replaces the public readout and the two live
    # dimensions. Only field conversion back to the public type lives here.
    fields=re.findall(r'pub (\w+): u64,',s.split('pub struct AnimationWork {')[1].split('}')[0])
    assert len(fields)==10
    s=s.replace('work: AnimationWork,\n    #[cfg(debug_assertions)]\n    socket_retained: [usize; 2],','book: k::G3MotionBook,')
    s=s.replace('work: AnimationWork::default(),\n            #[cfg(debug_assertions)]\n            socket_retained: [0; 2],','book: fresh_book(),')
    s=s.replace('self.0.borrow().work\n','let c=self.0.borrow().book.counts; AnimationWork{'+','.join(f'{f}:c.{f}' for f in fields)+'}\n')
    s=s.replace('self.0.borrow().socket_retained','let b=&self.0.borrow().book; [b.hosts as usize,b.moving as usize]')
    s=s.replace('self.0.borrow_mut().work = AnimationWork::default();','assert!(k::g3_motion_clear(&mut self.0.borrow_mut().book,false).unwrap());')
    assert 'book: k::G3MotionBook,' in s and 'book: fresh_book(),' in s and 'self.work.' not in s
    s=s.replace('if *view == scope && !socket(key) {','if k::g3_animation_refusal(scope_id(scope),scope_id(*view),true,*view==scope && socket(key),0,0,0).unwrap()==1 {')
    s=s.replace('self.instances.iter().flatten().filter(|s| s.scope == scope)','self.instances.iter().flatten()')
    s=s.replace('if let Some(code) = s.error[side].and(s.error[1]) {','''let result=k::g3_animation_refusal(scope_id(scope),scope_id(s.scope),false,false,side as u32,reason(s.error[0]),reason(s.error[1])).unwrap();
            if let Some(code) = message(result) {''')
    s=s.replace('if solids.lamps.is_some() {','if k::g3_animation_setup(true,solids.lamps.is_some(),false).unwrap()==1 {')
    reg=registry([('look',key,name) for kind,key,name in entries if kind=='animate'])
    reg=reg.replace('mod bridge; mod values_data;','').replace('g3_native::g3_list(', 'g3_native::g3_animation_list(')
    s=s.replace('components! { looks: [Animate] }',reg).replace('use exact_game_core::components;','')
    animated(src)
    path.write_text(s)
    return ['animate_clock.rs','palette_bytes.rs','animate_upload.rs','animate_draw.rs','model_animated.rs','animate.rs']

def scenes(run,work,game):
    trace=work/'animation-entries.tsv'
    os.environ['G3_ANIM_ENTRIES']=str(trace)
    def cargo(target,*args):
        return run('cargo','test','--offline','--locked','-p','exact-game-3d',target[0],*target[1:],
                   '--',*args,'--test-threads=2',cwd=game,merged=True)
    names=['animated::','animation_blends::','animation_ticks::','animation_pixels::','animation_states::']
    paused='animation_states::a_moved_paused_owner_and_its_palette_use_the_same_frame_phase'
    def divergence(cwd):
        raw=run('cargo','test','--offline','--locked','-p','exact-game-3d','--test','suite',
                '--','--ignored','--exact',paused,'--test-threads=1',cwd=cwd,merged=True,refuse=True)
        reason='assertion failed: !r.wants_frame(&sim, &v)'
        assert '3d/tests/animation_states.rs:299:9' in raw and reason in raw and '0 passed; 1 failed' in raw,raw[-1600:]
        return reason
    tree=Path(os.environ.get('RUST_TREE') or os.environ['EXACT3_BASE'])
    stock=divergence(tree/'game')
    trace.unlink(missing_ok=True)
    try:
        out=cargo(['--lib'],'clock::tests::')
        out+=cargo(['--test','suite'],*names)
        out+=cargo(['--test','suite'],'--ignored','--skip',paused,*names)
        adapter=divergence(game)
        assert stock==adapter
    finally:
        del os.environ['G3_ANIM_ENTRIES']
    entries={name:set() for name in re.findall(r'(?m)^test ([\w:]+)(?: - should panic)? \.\.\. ok$',out)}
    entries[paused]=set()
    for line in trace.read_text().splitlines():
        test,entry=line.split('\t')
        entries[test].add(entry)
    assert sum('clock::tests::' in t for t in entries)==2
    assert all(any(t.startswith(prefix) for t in entries) for prefix in names)
    assert {'g3_clock_pair_new','g3_clock_pair_set','g3_clock_pair_turn','g3_clock_pair_at','g3_clock_pair_flags','g3_clock_pair_key','g3_palette_stage','g3_palette_run','g3_palette_write','g3_animation_mark','g3_animation_write','g3_animation_visible','g3_animation_frame','g3_animation_build','g3_animation_open','g3_animation_pose','g3_animation_pair','g3_animation_playing','g3_animation_evaluate','g3_animation_material','g3_animation_bind','g3_animation_fragment','g3_animation_shader','g3_animation_report','g3_animation_active','g3_animation_playback','g3_animation_seek','g3_animation_slot','g3_animation_sync','g3_animation_changed','g3_animation_pipeline','g3_animation_registration','g3_animation_locate','g3_animation_until','g3_animation_wait','g3_animation_index','g3_animation_invalidate','g3_animation_notify','g3_animation_work','g3_animation_bake','g3_animation_setup','g3_animation_refusal','g3_animation_node','g3_animation_list'}<=set().union(*entries.values())
    failure=sorted(entries.pop(paused))
    assert failure
    return dict(passed=len(entries),entries={t:sorted(entries[t]) for t in sorted(entries)},
                known_failures=[dict(test=paused,stock=stock,adapter=adapter,entries=failure)])

def animated(src):
    # Reuse the rigid callback plumbing. The moving producer requests a
    # palette slot, defers over-capacity rows and has no culling extension.
    base=here.parents[2]/'models/oracle/adapter/sync.rs'
    s=base.read_text()
    s='use super::*;\n'+s[s.index('fn count(a:'):]
    s=s.replace('fn count(a: &Attached<()>','pub(super) fn count<M:Moving>(a: &Attached<M>')
    s=s.replace('fn sync_parts(','pub(super) fn sync<M:Moving>(').replace('a: &Attached<()>','a: &Attached<M>')
    s=s.replace('        let solid =',"""        let row=a.motion.motion().and_then(|motion|motion.borrow_mut().row(out.view(),owner,next.map(|i|s.models[i].entry.handle)));
        let solid =""")
    s=s.replace('mk::g3_models_sync(','mk::g3_animation_sync(')
    s=s.replace('            a.seeded(SolidsFault::StoodWithoutStandIn),','            row.is_some(),a.seeded(SolidsFault::StoodWithoutStandIn),')
    s=s.replace('look.pack_override(None)','look.pack_override(row)')
    s=s.replace('            let class = q.remaining;',"""            if let (Some(slot),Some(p))=(row,payload) {
                a.motion.animation().borrow_mut().defer(slot,out.view(),owner,look,p);
            }
            let class = q.remaining;""")
    s=s.replace('models, culling, ..','models, ..')
    i=s.index('                let draw = Draw::new(')
    j=s.index('            }\n        }\n        if q.detail & 32',i)
    s=s[:i]+"""                let sort=rule(req.completed,&pose);
                let words=[req.remaining as u32,(req.remaining>>32) as u32];
                let payload=payload.unwrap_or(shared);
                let old=out.record(owner,req.detail);
                let prior=old.map_or([0;2],|v|v.words);
                if mk::g3_animation_changed(old.is_some(),old.map_or(0,|v|v.sort),sort,old.is_some_and(|v|v.payload==Some(payload)),prior[0],prior[1],words[0],words[1]).unwrap(){
                    out.set(owner,req.detail,Draw::new(sort).payload(payload).words(words).ordered_by_pose(true));
                }
"""+s[j:]
    s=s[:s.rindex('}')]+"""
    drop(s);
    let mut motion=a.motion.animation().borrow_mut();
    while let Some(((scope,owner),(look,payload)))=motion.retry(){
        let row=motion.row(scope,&owner,Some(look.model.0));
        out.update_payload(payload,&look.pack_override(row));
    }
    motion.sync(changes,out);
}
"""
    (src/'model_animated.rs').write_text(s)

def extras(run,work,game):
    root=game/'3d'
    raw=(root/'examples/animated_wasm.rs').read_text()
    original=raw[raw.index('    let mut bytes'):raw.index('    Box::leak')]
    (root/'animation_browser.rs').write_text('fn browser(frames:&[exact_gpu_device::Frame])->Vec<u8>{\n'+
        original.replace('socket_scene::frames()', 'frames')+'out\n}\n')
    shutil.copyfile(here/'extra.rs',root/'g3_animation.rs')
    with (root/'Cargo.toml').open('a') as f:
        f.write('\n[[test]]\nname="g3_animation"\npath="g3_animation.rs"\n')
    trace=work/'animation-extra.tsv'
    os.environ['G3_ANIM_ENTRIES']=str(trace)
    trace.unlink(missing_ok=True)
    def cargo(target,*extra):
        return run('cargo','test','--offline','--locked','-p','exact-game-3d','--test',target,
                   '--',*extra,'--test-threads=1',cwd=game,merged=True)
    try:
        out=cargo('g3_animation')
        out+=cargo('suite','--ignored','palette_timing::')
    finally:
        del os.environ['G3_ANIM_ENTRIES']
    entries={name:set() for name in re.findall(r'(?m)^test ([\w:]+) \.\.\. ok$',out)}
    assert len(entries)==5,entries
    for line in trace.read_text().splitlines():
        test,entry=line.split('\t')
        entries[test].add(entry)
    assert 'g3_animation_cpu' in entries['animated_cpu']
    assert 'g3_palette_work' in entries['animated_stages']
    assert 'g3_animation_pose' in entries['palette_timing::crowd_device_frames']
    return {t:sorted(entries[t]) for t in sorted(entries)}
