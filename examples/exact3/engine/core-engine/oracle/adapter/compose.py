"""Reconcile consumers of the replacement owners after the group transforms."""


def install(src):
    # State computes the clock transition. The receiver session owns the bit.
    clock = src/'clock_arm.rs'
    code = clock.read_text()
    transition = 'self.timing.arm.transition(4,clock,shown,self.receiver.captured())[4]!=0'
    assert code.count('self.receiver.captured()='+transition)==1
    clock.write_text(code.replace('self.receiver.captured()='+transition+';',
                                  'self.receiver.capture('+transition+');'))

    # The fields index retains payloads in the order of its K-sorted words.
    fields = src/'publication_helpers.rs'
    code = fields.read_text()
    marker = '    impl Nodes {'
    assert code.count(marker)==1
    fields.write_text(code.replace(marker,marker+'''
        pub(crate) fn len(&self)->usize { self.payload.len() }
        pub(crate) fn iter(&self)->impl Iterator<Item=(u32,&(u64,u32))> {
            self.words[1..].chunks_exact(3).map(|row|(row[0]>>32) as u32).zip(&self.payload)
        }'''))
    structure = src/'publication/structure.rs'
    code = structure.read_text().replace('for (&node,key) in built.keyed.iter().map(|(n,k)|(n,*k))',
                                         'for (node,key) in built.keyed.iter().map(|(n,k)|(*n,*k))')
    structure.write_text(code)

    state = src/'state.rs'
    code = state.read_text().replace('self.entries.visits.is_empty()', 'self.entries.rows.is_empty()')
    # The host payload loan includes the bound flight. K supplies the
    # available count. Keep the original two state predicates distinct.
    code = code.replace('k:Session,\n    payloads:', 'k:core::cell::RefCell<Session>,\n    payloads:')
    code = code.replace('Self{k:session(),payloads:', 'Self{k:core::cell::RefCell::new(session()),payloads:')
    pos = code.index('pub(super) struct Commands<T')
    code = code[:pos]+code[pos:].replace('self.k.', 'self.k.get_mut().')
    code = code.replace('!self.pending_host_commands.is_empty()', '!self.pending_host_commands.payloads.is_empty()')
    code = code.replace('!self.resolved_host_commands.is_empty()',
                        '(self.resolved_host_commands.available_count()!=0)')
    code = code.replace('self.in_flight_host_commands.is_some()',
                        '(self.resolved_host_commands.payloads.len()>self.resolved_host_commands.available_count() as usize)')
    # End the temporary owner borrow before the next array element.
    marker = 'impl<T> Commands<T,true>{'
    assert code.count(marker)==1
    code = code.replace(marker, marker+'\n    fn available_count(&self)->u32 {self.k.borrow_mut().available(0).unwrap()}')
    state.write_text(code)
    terminal = src/'terminal_companion.rs'
    terminal.write_text(terminal.read_text().replace(
        'core::mem::take(&mut self.window.pending_host_commands)',
        'self.window.pending_host_commands.resolve()'))

    # Structure needs the tab URL spans as well as the ordered visit IDs.
    publish = src/'publish.rs'
    code = publish.read_text().replace('let rows = &self.view.entries.rows;', 'let rows = &self.view.entries;')
    # Both loans follow the single encoder outcome, including Ok(None).
    for call in ('self.view.scene.walked_from(base, tables)', 'self.view.scene.make(held, &projection.tables)'):
        marker = 'let encoded='+call+';'
        assert code.count(marker)==1, call
        code = code.replace(marker,'''let token=self.view.epoch.offer(self.view.generation,&projection)?;
                '''+marker+'''
                self.view.epoch.finish(token,self.view.generation,encoded.is_ok())?;''')
    marker = 'built.install(core, &mut self.view.numbers, last)?;'
    code = code.replace(marker,marker+'''
            let token=self.view.epoch.offer(self.view.generation,last)?;
            self.view.epoch.finish(token,self.view.generation,true)?;''')
    publish.write_text(code)
