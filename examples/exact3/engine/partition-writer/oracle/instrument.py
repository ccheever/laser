def instrument(src):
    served=src/'served.rs'
    code=served.read_text()+'''
impl Part {
    pub(crate) fn snapshot(&self)->[u64;8]{
        [self.grants,self.unknown.is_some() as u64,self.unknown.unwrap_or_default(),self.tending as u64,
        self.superseded as u64,self.waits[0] as u64,self.waits[1] as u64,self.waits[2] as u64]
    }
}
'''
    code=code.replace('!self.served.ranks(rows)','crate::bool_call(15,!self.served.ranks(rows))')
    code=code.replace('match self.served.head(engine)', 'match crate::collection_call(16,self.served.head(engine),|h|h.seq)',1)
    code=code.replace('match self.served.head(engine)', 'match crate::collection_call(17,self.served.head(engine),|h|h.seq)')
    code=code.replace('match self.served.commit(engine, grant, seq, rows)', 'match crate::collection_call(18,self.served.commit(engine,grant,seq,rows),|a|a.seq)')
    served.write_text(code)
    lib=src/'lib.rs'
    code=lib.read_text()
    for before,after in [
        ('match self.reopen() {','match reopen_call(self.reopen()) {'),
        ('match part.served.head(engine)', 'match collection_call(13,part.served.head(engine),|h|h.seq)'),
        ('match part.served.read(engine, *limit)', 'match collection_call(14,part.served.read(engine,*limit),|_|0)'),
        ('engine.maintenance_owed()', 'bool_call(10,engine.maintenance_owed())'),
        ('match engine.maintain()', 'match collection_call(11,engine.maintain(),|b|*b as u64)'),
        ('OriginPort::open(port, &app_id, &name)', 'origin_call(6,OriginPort::open(port, &app_id, &name))'),
        ('OriginPort::read(port, &from, false, limit)', 'origin_call(7,OriginPort::read(port, &from, false, limit))'),
        ('OriginPort::edit(engine, pending.edit)', 'edit_call(OriginPort::edit(engine, pending.edit))'),
        ('let reply=self.original_step();','let mut full=self.full(); CALLS.with_borrow_mut(Vec::clear); let reply=self.original_step();'),
        ('record("step",&row);','''let calls=CALLS.with_borrow(|v|v.clone());
            assert!(calls.len()<=18);
            full.push((calls.len()/3) as u64);
            full.extend(calls);
            full.resize(37,0);
            let code=match &reply{Step::Answered(Answer::Origin{reply,..})=>reply_code(reply),_=>0};
            full.extend([step,kind,code]);
            full.extend(self.full());
            record("step",&full);''')]:
        assert before in code,before
        code=code.replace(before,after)
    lib.write_text(code)
