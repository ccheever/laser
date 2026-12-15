"""Borrow one candidate snapshot. K requests transfers before its exchange."""
def patch(data,replace,adapter):
    data=replace(data,'    fn complete(&self) {','/// Once drained','}\n'+(adapter/'latch.rs').read_text())
    data=data.replace('inbox.thermal_callback', 'inbox.thermal_callback()')
    data=data.replace('struct State<W> {',(adapter/'deferred.rs').read_text()+'struct State<W> {')
    data=data.replace('deferred_focus: Arc<VecDeque<(bool, u64, u64)>>','deferred_focus: Arc<Deferred>')
    data=replace(data,'        drop(self.owner.take());','    }\n}', '''        for step in 0.. {
            match ash::ash_drop(step).unwrap() {
                1=>drop(self.owner.take()),
                2=>self.id.end.complete(),
                3=>self.shared.update(|state|state.windows.complete(&self.id)),
                0=>break,
                _=>unreachable!()
            }
        }
''')
    data=data.replace('if accepted && edge == Lifecycle::Destroy {','if ash::ash_close_edge(accepted,lifecycle::pack(edge).0).unwrap() {')
    data=replace(data,'        if self.inbox.closed {','    fn apply_edge(','''        let mut request=ash::ash_admit(self.inbox.closed,false,false).unwrap();
        if request==1 {request=ash::ash_admit(false,true,self.windows.full()).unwrap()}
        match request {
            0=>Err(WindowRefusal::Closed),
            2=>{
                self.post_lifecycle(Lifecycle::Destroy,at_ns,input_ns);
                Err(WindowRefusal::Capacity)
            },
            3=>Ok(()),
            _=>unreachable!()
        }
    }
    fn can_drain(&self)->bool {
        ash::ash_can_drain(self.inbox.pending(),!self.lifecycle.is_empty(),self.lifecycle_overflow!=0,
                           self.inputs.pending(),self.windows.can_drain()).unwrap()
    }

''')
    data=replace(data,'            let deferred =','                Arc::make_mut(&mut self.deferred_focus).push_back', '''            let backlog=!self.deferred_focus.is_empty();
            let admitted=!backlog && Arc::make_mut(&mut self.inputs).focus(focused,input_ns,stamp.at_ns);
            let effect=ash::ash_defer(backlog,admitted,focused,u32::try_from(self.inputs.len()).unwrap()).unwrap();
            if effect&1!=0 {
''')
    data=replace(data,'            if !focused {','        if accepted {', '''            if effect&2!=0 {self.loss_waits=effect&4!=0}
        }
''')
    data=replace(data,'                let held = !state.inbox.revokes_hold()', '            }\n        }\n        self.admit_input', '''                let revoked=state.inbox.revokes_hold();
                match ash::ash_repeat(revoked,!revoked && state.inputs.holds_key(key),key.repeat_count).unwrap() {
                    1=>return true,
                    2=>return false,
                    _=>{}
                }
''')
    data=data.replace('if density.is_finite() && density > 0.0 {','if ash::ash_density(density.to_bits()).unwrap() {')
    data=replace(data,'                if state.inbox.closed && !state.product_claimed {','            },\n        );', '''                match ash::ash_startup(state.inbox.closed,state.product_claimed,state.windows.needs_release()).unwrap() {
                    1=>Break((true,None)),
                    2=>Continue((false,Some(state.windows.take_ended()))),
                    _=>Break((false,None))
                }
''')
    data=data.replace('self.0.has_offered_activity(&state) || state.can_drain() || state.windows.has_work()',
                      'ash::ash_signal(self.0.has_offered_activity(&state),state.can_drain(),state.windows.has_work()).unwrap()')
    data=replace(data,'            self.0.apply_lifecycle(state);','            Continue(Some((','''            let mut handoff=None;
            let mut inputs=None;
            let mut lifecycle=VecDeque::new();
            let mut lifecycle_overflow=0;
            let mut inputs_pending=false;
            for step in 0.. {
                match ash::ash_frame(step,state.inputs.pending(),state.loss_waits).unwrap() {
                    0=>break,
                    1=>self.0.apply_lifecycle(state),
                    2=>handoff=Some(state.windows.drain()),
                    op @ (3|4)=>{
                        if op==3 {inputs=Some(Arc::make_mut(&mut state.inputs).claim())}
                        for (focused,at_ns,wall_ns) in std::mem::take(&mut state.deferred_focus).iter() {
                            assert!(Arc::make_mut(&mut state.inputs).focus(focused,at_ns,wall_ns));
                        }
                        inputs_pending=state.inputs.pending();
                    }
                    5=>lifecycle=state.lifecycle.take_prefix(state.save_suffix.take()),
                    6=>state.loss_waits=false,
                    7=>lifecycle_overflow=std::mem::take(&mut state.lifecycle_overflow),
                    8=>state.inbox.delivered(lifecycle.len()),
                    _=>unreachable!()
                }
            }
            let handoff=handoff.unwrap();
''')
    data=data.replace('state.lifecycle_overflow.saturating_add(overflow)', 'ash::ash_saturate(state.lifecycle_overflow as u64,overflow as u64).unwrap() as usize')
    data=data.replace('if state.inbox.closed || state.product_claimed {', 'if !ash::ash_writable(true,state.inbox.closed,state.product_claimed).unwrap() {')
    data=data.replace('if state.inbox.closed || state.windows.density == Some(density) {',
                      'if !ash::ash_writable(true,state.inbox.closed,state.windows.density==Some(density)).unwrap() {')
    data=data.replace('if !state.inbox.closed && state.windows.publish_staged', 'if ash::ash_writable(true,state.inbox.closed,false).unwrap() && state.windows.publish_staged')
    data=data.replace('if state.inbox.closed {','if !ash::ash_writable(true,state.inbox.closed,false).unwrap() {')
    data=data.replace('if !Arc::ptr_eq(&self.0.shared.identity, &id.crossing) || facts.derive().is_none() {',
                      'if !ash::ash_writable(Arc::ptr_eq(&self.0.shared.identity,&id.crossing),false,false).unwrap() || facts.derive().is_none() {')
    data=replace(data,'                if posted && read_revision.is_none() {','            },\n        );', '''                let (tag,payload)=lifecycle::pack(edge);
                let action=ash::ash_background(posted,read_revision.is_some(),tag==8,accepted).unwrap();
                state.inbox.thermal[0]=state.inbox.thermal_revision;
                assert!(ash::ash_thermal_store(&mut state.inbox.thermal,action,payload).unwrap(),"attempt to add with overflow");
                state.inbox.thermal_revision=state.inbox.thermal[0];
                if action&1!=0 {Continue((Some(accepted),true))} else {Break((Some(accepted),false))}
''')
    i=data.index('        let writer = self.0.background.lock().unwrap();',data.index('    fn post_background('))
    j=data.index('    pub fn input(',i)
    body=data[data.index('shared.update_after_snapshot(',i):data.index('        drop(writer);',i)]
    data=data[:i]+'''        let mut writer=None;
        let (mut result,mut posted)=(None,false);
        for step in 0.. {
            match ash::ash_writer_io(step,posted).unwrap() {
                0=>break,
                1=>writer=Some(self.0.background.lock().unwrap()),
                2=>{(result,posted)='''+body+'''                },
                3=>drop(writer.take()),
                4=>shared.signal(),
                _=>unreachable!()
            }
        }
        result
    }

'''+data[j:]
    i=data.index('        self.0.begin_frame_help();',data.index("Drop for FrameHandle<W>"))
    j=data.index('    }\n}',i)
    return data[:i]+'''        let mut handoff=None;
        let mut wake=None;
        for step in 0.. {
            match ash::ash_teardown(step).unwrap() {
                0=>break,
                1=>self.0.begin_frame_help(),
                2=>handoff=Some(self.0.update(|state|{
                    state.inbox.closed=true;
                    state.windows.end_all(None);
                    state.windows.drain()
                })),
                3=>wake=self.0.wake.write().unwrap().take(),
                4=>drop(handoff.take().unwrap().take(&self.0)),
                5=>drop(wake.take()),
                _=>unreachable!()
            }
        }
'''+data[j:]
