"""Install K decisions at the listener's dependency calls, preserving test modules."""
def install(src,here):
    path=src/'lib.rs'
    s=path.read_text()
    def section(start,end,new):
        nonlocal s
        a=s.index(start)
        b=s.index(end,a)
        s=s[:a]+new+s[b:]
    section('    cancelled: Vec<Ticket>,','    output: String,','    ended: Tickets,\n')
    section('        self.work.extend(', '        let cancelled =', '''        for w in s.engine()?.take_work() {
            assert!(self.ended.0.get_mut().issue(0,&dev_info(&w.capability.info())).unwrap());
            self.work.push(w);
        }
''')
    section('        self.ended.extend(', '        let record = self.record.take()', '        assert!(self.ended.0.get_mut().cancellations(0, &cancelled).unwrap());\n')
    for old,new in [
        ('!self.ended.contains(&w.capability.info().ticket)', 'self.ended.0.get_mut().outstanding(0, w.capability.info().ticket).unwrap()'),
        ('std::mem::take(&mut self.cancelled)', 'self.ended.drain()'),
        ('self.ended.push(capability.ticket);', 'assert!(self.ended.0.get_mut().retire(0, capability.ticket).unwrap());'),
    ]:
        assert s.count(old)==1,old
        s=s.replace(old,new)
    s+='\n'+(here/'history.rs').read_text()
    section('pub fn plan_flags(', 'fn code_names_role(', (here/'flags.rs').read_text())
    s=s.replace('role: &str) -> bool','role: u32) -> bool')
    section('                if text\n','                    return true;', '                if ffi::dev_role(text.as_bytes(),role).unwrap() {\n')
    section('                let mut legacy = false;', '                let engine = s.engine()?;', (here/'lookup.rs').read_text())
    s=s.replace('if verdict.delivered() {','''let disposition=ffi::dev_disposition(verdict==Verdict::Accepted,verdict==Verdict::CommitRefused,verdict==Verdict::ReplyRefused).unwrap();
                if disposition!=0 {''').replace('if matches!(verdict, Verdict::CommitRefused | Verdict::ReplyRefused) {','if disposition>=2 {').replace('return Ok(if verdict == Verdict::ReplyRefused {','return Ok(if disposition==3 {')
    s=s.replace('if matches!(record, Record::SetToken { .. }) && !wire["set_token"]["publication"].is_null()', '''let publication=matches!(record,Record::SetToken{..}) && !wire["set_token"]["publication"].is_null();
        if ffi::dev_design(0,true,publication,false).unwrap()==1''')
    section('            #[cfg(not(exact_apple_canvas))]\n            if !cfg!(test)', '            l.selections = Some(table);','''            let drain=!cfg!(exact_apple_canvas) && (!cfg!(test) || !SKIP_DRAIN);
            let mut op=ffi::dev_design(1,true,true,drain).unwrap();
            #[cfg(not(exact_apple_canvas))]
            if op==2 {
                exact_apple_images::drain_input(session)?;
                op=ffi::dev_design(op,true,true,drain).unwrap();
            }
            assert_eq!(op,3);
            (&mut *session.cast::<Session>()).engine()?.engine.replace_design_plan(&bytes)?;
            assert_eq!(ffi::dev_design(op,true,true,drain).unwrap(),4);
''')
    section('    if bytes.is_null() {\n        return 0;', '\n}\n/// # Safety', '''    let plan=if bytes.is_null(){None}else{exact_plan::Plan::decode(slice::from_raw_parts(bytes,len)).ok()};
    ffi::dev_plan_status(!bytes.is_null(),plan.is_some(),plan.as_ref().map_or(0,plan_flags)).unwrap()''')
    s=s.replace('matches!(verdict, Verdict::Accepted | Verdict::CommitRefused)','ffi::dev_disposition(verdict==Verdict::Accepted,verdict==Verdict::CommitRefused,false).unwrap()!=0')
    path.write_text(s)
