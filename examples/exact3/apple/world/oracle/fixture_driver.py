"""Lend the typed ECS and fixture fields to the same K library."""
def install(s,body,change,region):
    s=change(s,'if !any_identity && !G::registration().accepts_identity(saved, identity) {',
        '''let accepted=if any_identity {false} else {G::registration().accepts_identity(saved,identity)};
        if !crate::k::aw_identity(any_identity,accepted).unwrap() {''')
    s=change(s,'if next_anchors != self.last_anchors {','if crate::rendered::aw_changed(&self.last_anchors,&next_anchors) {')
    s=change(s,'self.view_points=facts.points.map(f64::from);','''let v=crate::k::aw_viewport(facts.points[0],facts.points[1]).unwrap();
        self.view_points=[v.x,v.y];''')
    s=change(s,'if self.owes_tick() || self.scene.dirty {','if crate::k::aw_next(self.owes_tick(),self.scene.dirty).unwrap() {')
    s=region(s,'        if extra_steps > 0 {','\n    }','        self.pending_steps=crate::k::aw_batch_end(self.pending_steps,extra_steps).unwrap();')
    s=change(s,'if !released || matches!(phase, PointerPhase::Up | PointerPhase::Cancel) {',
        'if crate::k::aw_accept_input(true,false,*released,matches!(phase,PointerPhase::Down | PointerPhase::Move)).unwrap() {')
    s=region(s,'        for name in std::mem::take(&mut self.held) {','\n    }','''        let mut op=0;
        loop {
            op=crate::k::aw_release(op,cfg!(exact_game_two_contacts),self.contact.is_some()).unwrap();
            match op {
                0=>break,
                1=>for name in std::mem::take(&mut self.held) {self.give(InputKind::Released(name));},
                #[cfg(exact_game_two_contacts)]
                2=>for event in self.sim.contact_cancellations(){self.give(event.kind);},
                3=>{
                    let at=self.contact.take().unwrap();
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
