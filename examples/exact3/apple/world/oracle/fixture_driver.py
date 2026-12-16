"""Lend the typed ECS and fixture fields to the same K library."""
from pathlib import Path
def install(s,body,change,region):
    s=change(s,'if !any_identity && !G::registration().accepts_identity(saved, identity) {',
        '''let accepted=if any_identity {false} else {G::registration().accepts_identity(saved,identity)};
        if !crate::k::aw_identity(any_identity,accepted).unwrap() {''')
    s=change(s,'last_anchors: Vec<WorldAnchor>,','history: crate::k::AwHistory, last_anchors: [crate::k::AwAnchorRow; MAX_ANCHORS],')
    s=change(s,'last_anchors: Vec::new(),','history: Default::default(), last_anchors: [Default::default(); MAX_ANCHORS],')
    s=region(s,'        if next_anchors != self.last_anchors {','        let cues = self.surface.take_haptics',Path('oracle/adapter/history.inc').read_text())
    s=change(s,'    focused: bool,','    touch: crate::k::AwTouch,')
    s=change(s,'            focused: true,','            touch: crate::k::AwTouch { focused:true, ..Default::default() },')
    s=change(s,'    contact: Option<[f64; 2]>,','')
    s=change(s,'            contact: None,','')
    s=change(s,'self.focused,matches!', 'self.touch.focused,matches!')
    s=region(s,'                    self.focused = *focused;', '                        self.release_held();',
        '                    if crate::k::aw_focus(&mut self.touch,*focused).unwrap() {\n')
    s=region(s,'                        let pressing = matches!(phase,','                        let pointer =', '''                        let code=match phase {
                            PointerPhase::Down=>0, PointerPhase::Move=>1, PointerPhase::Up=>2, PointerPhase::Cancel=>3,
                        };
                        if !crate::k::aw_touch(&mut self.touch,code,*released,at[0],at[1]).unwrap() {continue;}
''')
    s=change(s,'self.view_points=facts.points.map(f64::from);','''let v=crate::k::aw_viewport(facts.points[0],facts.points[1]).unwrap();
        self.view_points=[v.x,v.y];''')
    s=change(s,'if self.owes_tick() || self.scene.dirty {','if crate::k::aw_next(self.owes_tick(),self.scene.dirty).unwrap() {')
    s=region(s,'        if extra_steps > 0 {','\n    }','        self.pending_steps=crate::k::aw_batch_end(self.pending_steps,extra_steps).unwrap();')
    s=change(s,'if !released || matches!(phase, PointerPhase::Up | PointerPhase::Cancel) {',
        'if crate::k::aw_accept_input(true,false,*released,matches!(phase,PointerPhase::Down | PointerPhase::Move)).unwrap() {')
    s=region(s,'        for name in std::mem::take(&mut self.held) {','\n    }','''        let mut op=0;
        loop {
            op=crate::k::aw_release(op,cfg!(exact_game_two_contacts),self.touch.down).unwrap();
            match op {
                0=>break,
                1=>{
                    let mut cursor=Default::default();
                    while let Some(kind)=self.held.step(&mut cursor,"",false,true) {self.give(kind);}
                }
                #[cfg(exact_game_two_contacts)]
                2=>for event in self.sim.contact_cancellations(){self.give(event.kind);},
                3=>{
                    let prior=crate::k::aw_cancel_touch(&mut self.touch).unwrap();
                    let at=[prior.x,prior.y];
                    self.give(InputKind::Pointer(self.pointer(PointerPhase::Cancel,at)));
                }
                _=>unreachable!(),
            }
        }''')
    s=change(s,'m.topic == "world.say"', 'crate::k::aw_fixture_message(m.topic.as_bytes()).unwrap()')
    s=change(s,'c.messages.saturating_add(messages)','crate::k::aw_fixture_sum(c.messages,messages).unwrap()')
    s=change(s,'c.taps.saturating_add(taps)','crate::k::aw_fixture_sum(c.taps,taps).unwrap()')
    s=change(s,'        last: Option<Count>,\n        haptic_taps: u32,','        state: crate::k::AwFixture,')
    s=body(s,'record','''            let now=count(sim);
            let mut buf=[0;64];
            let n=crate::k::aw_fixture_record(&mut self.state,now.taps,now.messages,&mut buf).unwrap();
            (n!=0).then(||String::from_utf8(buf[..n as usize].to_vec()).unwrap())''','impl WorldSurface for Taps')
    s=body(s,'anchors','''            let a=crate::k::aw_fixture_anchor(view_points[0],view_points[1],count(sim).taps).unwrap();
            vec![WorldAnchor{id:a.id,screen_x:a.screen_x,screen_y:a.screen_y,depth:a.depth,visible:a.visible}]''','impl WorldSurface for Taps')
    s=change(s,'let fresh = taps.saturating_sub(self.haptic_taps);\n            self.haptic_taps = taps;',
        'let fresh=crate::k::aw_fixture_haptics(&mut self.state,taps).unwrap();')
    return s
