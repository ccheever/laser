def patch(data,adapter,replace):
    data=replace(data,'// Appends share the prior snapshot', '#[derive(Clone)]\nstruct Keys', (adapter/'queue.rs').read_text())
    data=replace(data,'        let mut current = self.queue.newest','    #[cfg(test)]\n    pub(crate) fn copy_settled_records', '''        self.queue.records().skip(1).zip(previous.queue.records())
            .take_while(|(new,old)| !std::ptr::eq(*new,*old)).count()
    }

''')
    data=data.replace('self.queue.len + self.moves.len + usize::from(self.overflow_loss.is_some())',
                      'ash::ash_input_len(self.queue.state[1],u32::try_from(self.moves.len).unwrap(),self.overflow_loss.is_some()).unwrap() as usize')
    data=data.replace('self.queue.len + self.moves.as_ref().map_or(0, |moves| moves.len)',
                      'ash::ash_input_len(self.queue.state[1],self.moves.as_ref().map_or(0,|m|u32::try_from(m.len).unwrap()),false).unwrap() as usize')
    data=data.replace('sample.at_ns.max(self.last_removal_ns)','ash::ash_pad_stamp(sample.at_ns,self.last_removal_ns).unwrap()')
    data=replace(data,'        sample.primary &= sample.phase == Phase::Down;', '        if canceled {','''        let start=ash::ash_primary(sample.primary,sample.phase as u32,u32::try_from(self.held_pointers).unwrap()).unwrap();
        sample.primary=start&1!=0;
        let canceled=start&2!=0;
''')
    data=replace(data,'        let id = sample.id as usize;', '    fn projectable(', '''        let id=ash::ash_pointer_id(sample.id).unwrap();
        (id!=32).then_some(id as usize)
    }

''')
    data=replace(data,'        if !self.focused || self.held_pointers == 0 {','    fn pointer_id(','''        let mut pending=samples.iter().peekable();
        let mut started=false;
        loop {
            match ash::ash_cancel(self.focused,u32::try_from(self.held_pointers).unwrap(),started,pending.peek().is_some()).unwrap() {
                0=>return Posted::Refused,
                1=>{
                    let sample=*pending.next().unwrap();
                    self.post_pointer(PointerSample{phase:Phase::Cancel,at_ns,
                        density:density.unwrap_or(sample.density),primary:false,..sample},Self::held_pointer);
                },
                2=>self.cancel_pointers(at_ns),
                3=>return Posted::Queued,
                _=>unreachable!()
            }
            started=true;
        }
    }

''')
    i=data.index('    pub(crate) fn post(&mut self, input: Input')
    j=data.index('    pub(crate) fn holds_key',i)
    part=replace(data[i:j],'        if !self.focused {','            Input::Pointer(sample) =>', '''        let tag=match input {
            Input::Pointer(_)=>0,Input::Key(_)=>1,Input::PadButton(_)=>2,Input::PadAxis(_)=>3,
            Input::PadRemoved{..}=>4,Input::Cancel{..}=>5,Input::Focus{..}=>6
        };
        let action=ash::ash_dispatch(tag,self.focused,u32::try_from(self.held_pointers).unwrap(),fresh).unwrap();
        match (action,input) {
''')
    for idx,pat in enumerate(['Input::Pointer(sample)','Input::Key(sample)','Input::PadButton(mut sample)','Input::PadAxis(mut sample)','Input::PadRemoved { device, at_ns }'],1):
        part=part.replace('            '+pat+' ',f'            ({idx},{pat}) ')
    part=part.replace('Input::Cancel { at_ns } if self.held_pointers != 0 =>','(6|7,Input::Cancel { at_ns }) =>').replace('if fresh {','if action==7 {')
    data=data[:i]+part+data[j:]
    data=data.replace('pointers: [Option<PointerSample>; POINTER_IDS],','contacts: Contacts,')
    data=data.replace('    held_pointers: usize,','').replace('    last_removal_ns: u64,','')
    data=data.replace('self.pointers = [None; POINTER_IDS];','self.contacts.reset();')
    data=data.replace('self.held_pointers = 0;', '').replace('self.held_pointers += 1;', '').replace('self.held_pointers -= 1;', '')
    data=data.replace('u32::try_from(self.held_pointers).unwrap()', 'self.contacts.held()')
    data=data.replace('self.last_removal_ns = at_ns;', 'self.contacts.removed(at_ns);')
    data=data.replace('self.last_removal_ns', 'self.contacts.0[1]')
    data=data.replace('self.pointers[id] = Some(sample);', 'self.contacts.write(id, sample);')
    data=data.replace('self.pointers[id] = None;', 'self.contacts.end(id);')
    data=data.replace('self.pointers[id]', 'self.contacts.read(id)')
    data=data.replace('anchors: [[f64; 2]; POINTER_IDS]', 'anchors: [ash::AshAnchor; POINTER_IDS]')
    data=data.replace('self.anchors[id] = sample.points_f64();',
        'assert!(ash::ash_origin(&mut self.anchors,id as u32,sample.x_px.to_bits(),sample.y_px.to_bits(),sample.density.to_bits()).unwrap());')
    # Preserve the deliberate linear scan used by the original cost test.
    data=data.replace('inputs\n                .pointers\n                .iter()', '(0..POINTER_IDS).map(|i|inputs.contacts.read(i))')
    data=data.replace('.and_then(|(_, held)| *held)', '.and_then(|(_, held)| held)')
    return data+'\n' +(adapter/'pointers.rs').read_text()
