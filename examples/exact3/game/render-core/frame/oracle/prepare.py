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
    s=splice(s,'                        if (pass.role == Role::DepthOnly) != depth','                        // Only a depth pass','''                        let prior=targets.iter_mut().find(|t|t.name==target);
                        match k::rc_plan_target(pass.role==Role::DepthOnly,depth,size.into_iter().all(|n|n>0),
                            prior.is_some(),prior.as_ref().is_some_and(|t|*t.attachment==pass.target),
                            self.fault(RenderFault::TargetAliases)).unwrap(){
                            0=>{},
                            1=>crate::refusal::pass_role_target(name,target),
                            2=>crate::refusal::pass_target_empty(name,target),
                            3=>crate::refusal::pass_target_redeclared(name,target),
                            _=>unreachable!()
                        }
''')
    s=splice(s,'                        if let Some(prior) = targets.iter_mut()', '                            prior.bound |= bound;', '''                        if let Some(prior)=prior{
''')
    return splice(s,'                    if (pass.role != Role::DepthOnly && own', '                }\n            }\n        }\n        let all', '''                    match k::rc_plan_read(pass.role==Role::DepthOnly,own==Some(*read),pass.color_only,
                        matches!(depth,PassTarget::Depth(n,_) if n==*read),targets.iter().any(|t|t.name==*read&&t.bound)).unwrap(){
                        0=>{},
                        1=>crate::refusal::pass_reads_own(name,read),
                        2=>crate::refusal::pass_reads_missing(name,read),
                        _=>unreachable!()
                    }
''')

def present(s):
    s=s.replace('        self.bytes.extend_from_slice(data);','''        let start=self.bytes.len();
        self.bytes.resize(start+data.len(),0);
        for (src,dst) in data.chunks(u32::MAX as usize).zip(self.bytes[start..].chunks_mut(u32::MAX as usize)){
            assert!(k::rc_frame_copy(src,dst).unwrap());
        }''')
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
    s=s.replace('if records == 0 && !slot.registered.report_empty {','''let visit=k::rc_report_visit(records,slot.registered.report_empty).unwrap();
                if visit==0 {''').replace('if records == 0 { &[] } else { passes }','if visit==1 { &[] } else { passes }')
    s=s.replace('        if let Some(view) = view {\n            if detach {','''        let action=k::rc_retire_action(view.is_some(),detach,pixels.is_some()).unwrap();
        if let Some(view) = view {
            if action==2 {''').replace('} else if pixels.is_some() {','} else if action==1 {')
    return s

def install(src):
    for name,adapt in [('producer/sync',draw),('frame/plan',plan),('frame',present),('report',report),('frame/report',look)]:
        p=src/(name+'.rs')
        text=p.read_text()
        result=adapt(text)
        assert result!=text
        p.write_text(result if name=='producer/sync' else result.replace('k::rc_','crate::rc_native::rc_').replace('k::RcStamp','crate::rc_native::RcStamp'))
