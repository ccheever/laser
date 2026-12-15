from .install_fragments import fragment
def section(text,start,end,value):
    a=text.index(start)
    b=text.index(end,a)
    return text[:a]+value+text[b:]

def session(text):
    text=section(text,'    fn run_next<','    fn take(&mut',fragment('session.rs'))
    text=section(text,'#[cfg(exact_native)]\nfn reserve_input','#[cfg(all(test, exact_native, not(feature',fragment('reserve.rs'))
    text=section(text,'    fn field_edit_queued','\n}\n',fragment('field.rs'))
    text=text.replace('Session::prepare(engine, open == Some(true))','Session::prepare(engine,k::aim_create(open.is_some(),open.unwrap_or(false),true).unwrap()==1)')
    text=text.replace('Err(error) if open.is_some()', 'Err(error) if k::aim_create(open.is_some(),false,false).unwrap()==2')
    text=text.replace('self.shown != Some(shown) || (!SKIP_TARGET && !self.accepts_shown_target(target))',
        '!k::aim_post(self.shown==Some(shown),SKIP_TARGET,self.shown==Some(shown) && !SKIP_TARGET && self.accepts_shown_target(target),true).unwrap()')
    text=text.replace('self.shown != Some(shown)','!k::aim_post(self.shown==Some(shown),true,false,false).unwrap()')
    text=text.replace('field && self.shown_field_secure(target)','k::aim_secure(field,false,true,self.shown_field_secure(target)).unwrap()')
    text=text.replace('key && self.shown_field_secure(target)','k::aim_secure(key,false,true,self.shown_field_secure(target)).unwrap()')
    text=text.replace('if verdict != Verdict::Queued','if !k::aim_run_posted(verdict as u32).unwrap()')
    text=section(text,'    if n == 0 {','        return s.base.record(Err(','''    let op=k::aim_size_start(n==0,!records.is_null(),!arena.is_null(),len as u64).unwrap();
    if op==0 {return true}
    if op==1 {
''')
    text=section(text,'        let text = bytes','            return s.base.record(Err(','''        if !k::aim_size_source(bytes,r.source_offset,r.source_count).unwrap() {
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
    return text
