from pathlib import Path
import os, re, shutil
here=Path(__file__).resolve().parent

def install(src):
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
    path.write_text(s)
    return ['animate_clock.rs','palette_bytes.rs','animate_upload.rs','animate_draw.rs','animate.rs']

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
    assert {'g3_clock_pair_new','g3_clock_pair_set','g3_clock_pair_turn','g3_clock_pair_at','g3_clock_pair_flags','g3_clock_pair_key','g3_palette_stage','g3_palette_run','g3_palette_write','g3_animation_mark','g3_animation_write','g3_animation_visible','g3_animation_frame','g3_animation_build','g3_animation_open','g3_animation_pose','g3_animation_pair','g3_animation_playing','g3_animation_evaluate','g3_animation_material','g3_animation_bind','g3_animation_fragment','g3_animation_shader','g3_animation_report'}<=set().union(*entries.values())
    failure=sorted(entries.pop(paused))
    assert failure
    return dict(passed=len(entries),entries={t:sorted(entries[t]) for t in sorted(entries)},
                known_failures=[dict(test=paused,stock=stock,adapter=adapter,entries=failure)])
