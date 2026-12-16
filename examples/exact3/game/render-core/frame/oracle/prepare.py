"""Replace the host implementations in the disposable integration tree."""

def splice(s,start,end,body):
    a=s.index(start)
    return s[:a]+body+s[s.index(end,a):]

def draw(s):
    s=splice(s,'        Draw {\n            sort,','            poses: None,','''        let d=k::rc_draw_new(sort).unwrap();
        assert_eq!((d.flags,d.payload,d.poses,d.clip_id,d.count),(0,0,0,0,0));
        Draw {
            sort:d.sort,
            payload: None,
            words:[d.words0,d.words1],
''')
    s=s.replace('            clip: 0,\n            clip_id: None,','            clip: d.clip,\n            clip_id: None,',1)
    return s.replace('        self.words = words;', '''        let mut d=k::rc_draw_new(self.sort).unwrap();
        assert!(k::rc_draw_words(&mut d,words[0],words[1]).unwrap());
        self.words=[d.words0,d.words1];''')

def plan(s):
    s=s.replace('for (producer, slot) in self.slots.iter().enumerate() {','''for slot in &self.slots {
                let producer = slot.registered.header.owner as usize;''')
    # Scalar flags stand in for borrowed PassTarget equality. The caller's
    # closure may substitute the post attachment for the declared source.
    s=splice(s,'    let pass = &passes[n];','fn check_depth','''    let mut local=[0u8;32];
    let mut extra;
    let flags=if passes.len()<=local.len(){&mut local[..passes.len()]}else{
        extra=vec![0;passes.len()];&mut extra[..]
    };
    for (at,p) in passes.iter().enumerate(){
        if !p.color_only && (at==n || depth_source(at,p)==source){
            flags[at]=if p.clear_depth {2}else{1};
        }
    }
    let action=k::rc_depth_ops(flags,n as u32,matches!(source,PassTarget::Depth(..)),seeded).unwrap();
    assert!(action<8);
    if action==0{return None}
    Some((if action&2!=0{DepthLoad::Load}else{DepthLoad::Clear(Scalar::new(0.0))},
          if action&4!=0{Keep::Store}else{Keep::Discard}))
}

''')
    s=splice(s,'        let earlier = passes[..at]', '            crate::refusal::shared_depth', '''        let mut local=[0u8;32];
        let mut extra;
        let flags=if at<=local.len(){&mut local[..at]}else{extra=vec![0;at];&mut extra[..]};
        for (i,p) in passes[..at].iter().enumerate(){
            flags[i]=if p.target==source && p.depth_from.is_none() && !p.color_only {1}
                else if p.depth_from==Some(source)&&p.clear_depth {2}else{0};
        }
        if !k::rc_depth_live(flags,pass.color_only,pass.clear_depth,
            source.extent(pixels)==pass.target.extent(pixels)).unwrap(){
''')
    s=s.replace('self.range.1 >= 3 && !self.spans.is_empty()', 'k::rc_plan_emits(self.range.1,!self.spans.is_empty()).unwrap()')
    s=splice(s,'    plans\n        .iter()', 'pub(super) fn check_colour_reads', adapter('has_draws')+'\n')
    s=splice(s,'    let mut colour_targets', 'impl Renderer {', adapter('colours'))
    s=splice(s,'        struct Target<', '        let all = self.fault', adapter('checks'))
    return splice(s,'                    let wrong_color', '                }\n                if !batches.is_empty()', adapter('pipeline'))

def adapter(name):
    from pathlib import Path
    return (Path(__file__).parent/'adapter'/(name+'.rs')).read_text().replace('k::Rc','crate::rc_native::Rc')

def present(s):
    s=splice(s,'                let mut pipelines = Vec::new();','                for texture in self.gpu.reads(i)',adapter('inputs'))
    s=splice(s,'    #[inline(never)]\n    pub fn push', '    /// Writes the runs', adapter('writer')+'\n')
    s=s.replace('let offset = (base + start) as u64 * stride;', 'let offset = k::rc_frame_upload(base,start,stride).unwrap();')
    s=splice(s,'        let same = self.lifetime','        let facts = Facts',adapter('seat'))
    s=s.replace('    pub fn frame(&mut self,',adapter('post')+'\n'+'    pub fn frame(&mut self,')
    s=s.replace('if let Some((_, hooks)) = self.post {\n            (hooks.frame)',
        'if k::rc_renderer_frame(self.frame_actions()).unwrap() {\n            let hooks=self.post.unwrap().1;\n            (hooks.frame)')
    s=splice(s,'        if self.seats.len() > 1', '        self.draw_schedule::<true, false>', """        let action = k::rc_renderer_frame_scheduled(self.frame_actions(), self.seats.len() as u64,
            self.tracks_view_geometry(), self.fault(RenderFault::TrackingLeftToHost)).unwrap();
        if action & 1 != 0 { self.track_view_geometry(); }
        if action & 2 != 0 {
            return (self.post.unwrap().1.scheduled.unwrap())(self, sim, view, phase, target, passes);
        }
""")
    s=s.replace('!(0.0..=1.0).contains(&phase)', '!k::rc_frame_phase(phase.to_bits()).unwrap()')
    s=splice(s,'            let mut at = 0usize;', '            let mut reads = Vec::new();',
        adapter('dimensions')+'            let mut through_words = [0; gpu::MAX_READS * 16];\n')
    s=splice(s,'                    if reads.len() < 2', '                    reads.push(texture);',
        """                    let start = reads.len() * 16;
                    through_words[start..start+16].copy_from_slice(&through.map(f32::to_bits));
""")
    s=s.replace('            (self.write_globals)', """            assert!(k::rc_frame_globals(&matrix.map(f32::to_bits), &through_words[..reads.len()*16],
                globals_size[0], globals_size[1], phase.to_bits(), self.gpu.instance_base(),
                self.fault(RenderFault::ReadsTwoMatrices), &mut globals).unwrap());
            (self.write_globals)""")
    s=s.replace('b.emits() && b.geometry != u32::MAX && b.scope.is_some()', 'k::rc_frame_geometry(b.emits(),b.geometry,b.scope.is_some()).unwrap()')
    s=s.replace('            if let Some(draw) = self\n                .blended', """            let allow_blend = k::rc_frame_blend(LIT,lit,has_clips,
                matches!(pass.camera,PassCamera::Screen)).unwrap();
            if let Some(draw) = self
                .blended""")
    s=s.replace('LIT && lit && !has_clips && !matches!(pass.camera, PassCamera::Screen)', 'allow_blend')
    s=splice(s,'            let pass_msaa = configured_samples', '            let samples = if pass_msaa', '''            let pass_msaa=k::rc_frame_msaa(configured_samples!=SampleCount::One,depth_only,
                pass.post.is_some(),pass.encoded_only,clear.is_some(),self.gpu.has_lit_post,
                matches!(pass.target,PassTarget::Linear(..)),depth_ops.is_some(),
                matches!(&depth_ops,Some((DepthLoad::Clear(_),_))),
                matches!(&depth_ops,Some((_,Keep::Discard)))).unwrap();
''')
    s=splice(s,'            let without_depth = !FIXED','            let selection = ','''            let without_depth=k::rc_frame_no_depth(FIXED,pass.color_only,hud_depth_fault,MULTI,
                matches!(pass.target,PassTarget::View)).unwrap();
''')
    s=splice(s,'        let moving =\n            self.poses.moving()', '        let epoch = self.epoch;', '''        let camera_moving=facts.before.is_some_and(|b|b!=facts.camera);
        let poses_moving=self.poses.moving();
''')
    return splice(s,'        seat.stamp = Some(Stamp {', '        seat.arena = w.bytes.len();', '''        let id=match key{TargetKey::Surface(n)|TargetKey::Texture(n)=>n};
        let stamp=k::rc_frame_stamp(epoch,seat.epoch,id,phase.to_bits(),producer_moving,poses_moving,camera_moving,post_moving).unwrap();
        seat.stamp=Some(Stamp{
            epochs:(stamp.world,stamp.overlay),settled:stamp.settled!=0,
            target:match key{TargetKey::Surface(_)=>TargetKey::Surface(stamp.target),TargetKey::Texture(_)=>TargetKey::Texture(stamp.target)}
        });
''')

def report(s):
    from pathlib import Path
    import re
    pattern=r'let payload = record\s+\.payload\s+\.map\(\|(\w+)\| self.store.payloads.mirror.get\(\1.index\)\)(?:\s+\.unwrap_or\(&\[\]\))?;'
    s,n=re.subn(pattern,'let payload = self.store.payloads.mirror.report_payload(record.payload);',s)
    assert n==3 and s.count('payload: payload.unwrap_or(&[])')==2
    s=s.replace('payload: payload.unwrap_or(&[])','payload')
    placed = (Path(__file__).parent/'adapter/placed.rs').read_text()
    s=splice(s,'    pub fn new(rect:', '\n}\n\n/// One record a view draws', placed)
    s=s.replace('k::RcPlaced','crate::rc_native::RcPlaced')
    s=splice(s,'        let Some(range) = self.record.poses.filter', '        mix(before, now, self.phase)', '''        let range=self.record.poses;
        let index=k::rc_report_bone(range.is_some(),range.map_or(0,|r|r.first),range.map_or(0,|r|r.len),at).unwrap();
        if index==1<<32 {crate::refusal::bone_missing();}
        let (before,now)=(self.pair)(index as u32);
''')
    return s.replace('self.tick.0.saturating_sub(1)','k::rc_report_tick(self.tick.0).unwrap()')

def look(s):
    from pathlib import Path
    import runpy
    s=runpy.run_path(str(Path(__file__).parent/'adapter/reporting.py'))['adapt'](s)
    s=splice(s,'        let Some((virtual_size, viewport))', '    }\n}\n\n/// The totals', '''        let mut words=rect.map(f32::to_bits);
        let grid=self.pixel_grid.map(|([w,h],[x,y,sw,sh])|[w,h,x,y,sw,sh]);
        assert!(k::rc_virtual_rect(grid.as_ref().map_or(&[][..],|g|&g[..]),&mut words).unwrap());
        words.map(f32::from_bits)
''')
    s=splice(s,'        if self.fault(RenderFault::PostAlwaysWantsFrame)', '    }\n\n    /// The look report', '''        let force=self.fault(RenderFault::PostAlwaysWantsFrame);
        let scheduled=!seat.schedule.is_empty();
        let paused=sim.is_paused();
        let deadline=!paused && !(force&&scheduled) && self.deadlines.iter().any(|&(producer, deadline)| {
            deadline(&*self.slots[producer].producer, view.id()).is_some_and(|end| sim.tick()<=end)
        });
        let stamp=seat.stamp.as_ref();
        let (world,overlay)=stamp.map_or((0,0),|s|s.epochs);
        let prior=k::RcStamp{world,overlay,settled:stamp.is_some_and(|s|s.settled) as u8,target:0};
        k::rc_frame_wants(&prior,self.epoch,seat.epoch,scheduled,force,paused,deadline,seat.rig_moving,
            !deadline && !seat.rig_moving && !(force&&scheduled) && self.writing()).unwrap()
''')
    s=splice(s,'        let passes = schedule.unwrap_or','        let id = self.id(view);', """        let passes = match k::rc_report_schedule(schedule.is_some(),!seat.schedule.is_empty()).unwrap() {
            0 => &SCHEDULE[..], 1 => &seat.schedule, 2 => schedule.unwrap(), _ => unreachable!(),
        };
""")
    draw=s[s.index('                    let mut counted = Pass'):s.index('\n                }\n                let mut reported')]
    loan=s[s.index('                let mut reported ='):s.index('\n            }\n        }\n        report')]
    body=adapter('count').replace('DRAW_LOAN',draw.replace('&mut report.totals.draws','&mut draws')).replace('REPORT_LOAN',loan)
    s=splice(s,'            totals: Totals {','        let current =', '            totals: Totals::default(),\n        };\n')
    s=splice(s,'        for slot in &self.slots {','        report\n',body)
    s=s.replace('stamp.target == key', """{
                let parts = |t| match t {
                    TargetKey::Surface(n) => (true, n),
                    TargetKey::Texture(n) => (false, n),
                };
                let (surface, id) = parts(key);
                let (old_surface, old_id) = parts(stamp.target);
                k::rc_retire_stamp(surface, id, old_surface, old_id).unwrap()
            }""")
    s=s.replace('        if let Some(view) = view {\n            if detach {','''        let action=k::rc_retire_action(view.is_some(),detach,pixels.is_some()).unwrap();
        if let Some(view) = view {
            if action==2 {''').replace('} else if pixels.is_some() {','} else if action==1 {')
    return s

def install(src):
    import runpy
    from pathlib import Path
    runpy.run_path(str(Path(__file__).parent/'adapter/contracts.py'))['build'](src)
    for name,adapt in [('producer/sync',draw),('frame/plan',plan),('frame',present),('report',report),('frame/report',look)]:
        p=src/(name+'.rs')
        text=p.read_text()
        result=adapt(text)
        assert result!=text
        p.write_text(result if name=='producer/sync' else result.replace('k::rc_','crate::rc_native::rc_').replace('k::RcStamp','crate::rc_native::RcStamp'))
    runpy.run_path(str(Path(__file__).parent/'adapter/lifecycle.py'))['install'](src)
    with (src/'mirror.rs').open('a') as out:
        out.write((Path(__file__).parent/'adapter/payload.rs').read_text())
