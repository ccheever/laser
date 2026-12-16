from .install_fragments import fragment
def section(text,start,end,value):
    a=text.index(start)
    b=text.index(end,a)
    return text[:a]+value+text[b:]

def session(text):
    text=section(text,'    #[cfg(exact_native)]\n    fn shown_field_secure','    fn run_next<','')
    text=section(text,'#[cfg(exact_native)]\nimpl ImageSession {','#[cfg(exact_native)]\nfn reserve_input','')
    text=section(text,'    fn run_next<','    fn take(&mut',fragment('session.rs'))
    text=section(text,'#[cfg(exact_native)]\nfn reserve_input','#[cfg(all(test, exact_native, not(feature',fragment('reserve.rs'))
    text=section(text,'    fn field_edit_queued','\n}\n',fragment('field.rs'))
    text=text.replace('Session::prepare(engine, open == Some(true))','Session::prepare(engine,k::aim_create(open.is_some(),open.unwrap_or(false),true).unwrap()==1)')
    text=text.replace('Err(error) if open.is_some()', 'Err(error) if k::aim_create(open.is_some(),false,false).unwrap()==2')
    text=text.replace('self.shown != Some(shown) || (!SKIP_TARGET && !self.accepts_shown_target(target))',
        '!k::aim_post(self.shown==Some(shown),SKIP_TARGET,self.shown==Some(shown) && !SKIP_TARGET && self.accepts_shown_target(target),true).unwrap()')
    text=text.replace('self.shown != Some(shown)','!k::aim_post(self.shown==Some(shown),true,false,false).unwrap()')
    text=text.replace('field && self.shown_field_secure(target)','k::aim_secure(field,false,true,self.shown_field_secure(target)).unwrap()')
    text=section(text,'    if n == 0 {','        return s.base.record(Err(','''    let op=k::aim_size_start(n==0,!records.is_null(),!arena.is_null(),len as u64).unwrap();
    if op==0 {return true}
    if op==1 {
''')
    text=section(text,'        let text = bytes','            return s.base.record(Err(','''        if !k::aim_size_range(len as u64,r.source_offset,r.source_count).unwrap()
            || !k::aim_size_source(&bytes[r.source_offset as usize..][..r.source_count as usize],0,r.source_count).unwrap() {
''')
    text=text.replace('        sizes.push(ImageSize {','''        // The K check established both the range and UTF-8 validity.
        let source=std::str::from_utf8(&bytes[r.source_offset as usize..][..r.source_count as usize]).unwrap();
        sizes.push(ImageSize {''')
    text=text.replace('Verdict::Accepted | Verdict::Idle | Verdict::Dropped => Ok(())','v if k::aim_size_result(v as u32).unwrap()=> Ok(())')
    text=section(text,'    if session != header.session','        return s.base.record(Err(','''    let action=k::aim_scroll_step(session,header.session,offset,maximum,SEED.into()).unwrap();
    if action==0 {
''')
    text=text.replace('SEED != SKIP_EARLIER_INPUT','action!=1').replace('SEED == KERNEL_SLOT_ONLY','action==2').replace('SEED == ALLOW_OLD_SCROLL','action==4')
    text=text.replace('Ok(Verdict::Accepted | Verdict::Idle) => s.base.run()','Ok(v) if k::aim_scroll_finish(v as u32,SEED.into()).unwrap()==1=>s.base.run()')
    text=text.replace('Ok(Verdict::Dropped) if SEED != REFUSE_DROPPED_SCROLL','Ok(v) if k::aim_scroll_finish(v as u32,SEED.into()).unwrap()==2')
    text=section(text,'        match result {\n            Ok(r) => r.map_or','\n    }\n}',"""        match k::aim_finish_take(result.is_ok(),matches!(result, Ok(Some(_)))).unwrap() {
            0 => ptr::null_mut(),
            1 => Box::into_raw(Box::new(result.unwrap().unwrap())).cast(),
            2 => {
                self.base.record(Err(result.err().unwrap()));
                ptr::null_mut()
            }
            _=>unreachable!()
        }""")
    text=section(text,'    let value = (*raw.cast::<snapshot::Held>())','    *count = value.len();',"""    let row=(*raw.cast::<snapshot::Held>()).scene.row::<scene::ImageSource>(node);
    let value=match k::aim_source_slot(row.is_some()).unwrap() {
        0=>"",
        1=>row.unwrap().1.as_str(),
        _=>unreachable!()
    };
""")
    return text
