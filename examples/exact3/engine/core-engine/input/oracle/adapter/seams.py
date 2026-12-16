"""Install storage and publication hooks in the disposable Rust tree."""
def window(text,body,span,part):
    text=span(text,'    pub(super) pending_host_commands:', '    pub(super) points:', '    pub(super) pending_host_commands: command_wire::Commands,')
    for start in range(2):
        text=span(text,'            pending_host_commands: Vec::new(),','            in_flight_host_commands: None,','            pending_host_commands: command_wire::Commands::new(),').replace('            in_flight_host_commands: None,','',1)
    return text+'\n'+part('queue')

def publish(text,body,span,part):
    text=text.replace('self.view.last = Some(projection);','self.view.promote_input::<DATA>(); self.view.last = Some(projection);')
    text=span(text,'                if self\n                    .window\n                    .in_flight_host_commands','            }\n        } else if', '                self.window.pending_host_commands.drain(Some(shown),true);')
    # PublicationState.covered_headers: K replaces the set and reports the change.
    text=span(text,'            if next_covered != self.view.covered_headers {','        }\n        // A live design edit',
        """            if let Some((leaving, entering)) = self.view.covered_headers.publish(next_covered.into_iter()) {
                if let Some(session) = &mut self.session {
                    let _ = session.set_covered_headers(&leaving, &entering);
                }
                return self.walk_native(allowed);
            }""")
    return span(text,'                let cmds = core::mem::take(&mut self.window.resolved_host_commands);','            }\n        }\n        Ok(())','                self.window.pending_host_commands.bind(ack);')

def commands(text):
    return text.replace('core::mem::take(&mut self.window.pending_host_commands)','self.window.pending_host_commands.resolve()').replace('self.window.resolved_host_commands.push','self.window.pending_host_commands.resolved').replace('.resolved_host_commands\n                        .push(','.pending_host_commands\n                        .resolved(')

def state(text,body,span,part):
    text=window(text,body,span,part)
    text=text.replace('    pub(super) turns: Vec<Turn>,','    pub(super) turns: TurnPool,')
    text=body(text,'next_index','        self.turns.k.0.borrow_mut().next_turn(0).unwrap()')
    text=body(text,'since','''        let first=self.turns.k.0.borrow_mut().since(0,from).unwrap();
        self.turns[first as usize..].to_vec()''')
    text=span(text,'        let kept = self.turns.len()', '        let forgotten = self.forgotten;', '''
        let k=self.turns.k.0.get_mut();
        let size=k.discard(0,before,&mut []).unwrap();
        if size!=0{
            let mut released=vec![0;size as usize];
            assert_eq!(k.discard(0,before,&mut released).unwrap(),size);
            self.turns.payloads.drain(..size as usize);
        }
        self.forgotten=k.next_turn(0).unwrap()-self.turns.payloads.len() as u64;''')
    text=text.replace('release_room(&mut self.turns);','release_room(&mut self.turns.payloads);')
    text=text.replace('    pub(super) last: Option<publication::Projection>,','''    pub(super) last: Option<publication::Projection>,
    input_view:Storage,
    input_handle:u32,
    input_generation:u32,''')
    text=text.replace('            last: None,','''            last: None,
            input_view:Storage::default(),input_handle:0,input_generation:0,''')
    text=text.replace('covered_headers: alloc::collections::BTreeSet<exact_core::SlotId>,','covered_headers: CoveredHeaders,')
    return text+'\n'+part('storage')+'\n'+part('headers')

def publisher(text,body,span,part):
    text=text.replace('    parts: Vec<Revision>,','''    pool:BTreeMap<u32,Revision>,
    k:crate::state::Storage,''')
    text=text.replace('impl Behind {','''impl Behind {
    fn take(&mut self)->Vec<Revision>{
        let mut handles=[0;BEHIND];
        let n=self.k.0.get_mut().take_parts(0,&mut handles).unwrap();
        handles[..n as usize].iter().map(|h|self.pool.remove(h).unwrap()).collect()
    }
    fn settle(&mut self, snapshot:&mut Snapshot, whole:bool,read:bool)->Result<bool,String>{
        match self.k.0.get_mut().action(0,whole,read).unwrap(){
            0=>return Ok(false),
            1=>self.each(snapshot)?,
            2=>self.folded(snapshot)?,
            3=>{},
            _=>unreachable!(),
        }
        Ok(true)
    }''')
    text=text.replace('self.parts.drain(..)','self.take()').replace('core::mem::take(&mut self.parts)','self.take()')
    text=text.replace('    settle: fn(&mut Behind, &mut Snapshot) -> Result<(), String>,','')
    text=text.replace('            shown: RefCell::new((Snapshot::default(), Behind::default())),\n            settle: Behind::each,','''            shown:{
                let mut behind=Behind::default();
                assert!(behind.k.0.get_mut().snapshot(0,false).unwrap());
                RefCell::new((Snapshot::default(),behind))
            },''')
    text=text.replace('self.settle = Behind::folded;', 'assert!(self.shown.get_mut().1.k.0.get_mut().snapshot(0,true).unwrap());')
    text=text.replace('(self.settle)(behind, snapshot)\n','behind.settle(snapshot,false,true)\n')
    text=text.replace('if whole || behind.parts.len() >= BEHIND {\n                (self.settle)(behind, snapshot)?;', 'if behind.settle(snapshot,whole,false)? {')
    return text.replace('behind.parts.push(part);','''let handle=behind.k.0.get_mut().append_part(0).unwrap();
                assert!(handle!=0 && behind.pool.insert(handle,part).is_none());''')

def dialogs(text,body,span,part):
    text=text.replace('in_flight: Option<(Acknowledgement, Vec<DialogCommand>)>,','in_flight: crate::state::Storage,')
    text=text.replace('self.in_flight = None;', 'self.in_flight=Default::default();')
    text=text.replace('self.view.dialogs.in_flight = Some((ack, commands));','''let items:Vec<_>=commands.into_iter().map(|c|u64::from(c.target) |
                (u64::from(c.action==DialogAction::ShowModal)<<32)).collect();
            assert!(self.view.dialogs.in_flight.0.get_mut().freeze(0,ack.session,ack.generation,ack.revision,&items).unwrap());''')
    text=text.replace('let fl = d.in_flight.as_ref().map_or(&[][..], |(_, c)| c);','let flight=d.in_flight.0.borrow_mut().showing(0).unwrap();')
    text=text.replace('d.pending.iter().chain(fl).any(|c| c.action == s)','flight || d.pending.iter().any(|c| c.action == s)')
    text=body(text,'clear_dialog_flight','        self.view.dialogs.in_flight.0.get_mut().acknowledge(0,shown.session,shown.generation,shown.revision).unwrap();')
    return span(text,'        let commands = match self.view.dialogs.in_flight.take()', '        Ok(commands)', '''
        let k=self.view.dialogs.in_flight.0.get_mut();
        let n=k.acknowledge(0,shown.session,shown.generation,shown.revision).unwrap();
        let commands=(0..n).map(|i|{
            let item=k.dialog(0,i).unwrap();
            DialogCommand{target:item as u32,action:if item>>32==1{DialogAction::ShowModal}else{DialogAction::Close}}
        }).collect();''')

def covered(text,body,span,part):
    text=span(text,'        let covers = |nodes: &[u64]|', '        if let Some(covered) = self.view.covered.read', '''
        let mut path=Vec::new();
        session.reader().ancestor(id,|at|{path.push(number(at));false});
        let covers=|nodes:&[u64]|{
            let mut found=vec![0;path.len()];
            input_k::ce_input_covered_path(nodes,&path,&mut found).unwrap()!=0
        };''')
    text=span(text,'        let covered = |at| nodes.contains(&at);','\n    }','        self.view.covered.read(&moved,covers).unwrap()','fn judged(')
    return span(text,'pub(super) struct Covered(', '/// The nodes of the entries',part('covered'))

def receiver(text):
    text=text.replace("""self
                .receiver
                .refused
                .binary_search(&target.revision)
                .is_ok()""","self.receiver.refused.contains(target.revision)")
    return text.replace('self.receiver.captured = false;', 'self.receiver.capture(false);').replace(
        'self.receiver.captured = true;', 'self.receiver.capture(true);').replace(
        'self.receiver.captured','self.receiver.captured()')
