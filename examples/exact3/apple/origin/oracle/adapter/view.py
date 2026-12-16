from pathlib import Path
from .install import body, replace

def install(src,work):
    with (src/'lib.rs').open('a') as f:
        f.write(f'\n#[path="{work}/qabi/queue.rs"] mod queue;\n')
    p=src/'presentation.rs'
    s=p.read_text()
    s=replace(s,'use std::collections::VecDeque;', 'use crate::queue;')
    s=replace(s,'waiting: VecDeque<Arrival>', 'waiting: Queue')
    i=s.index("    /// The deferred run:")
    s=s[:i]+s[s.index("    /// The clock reaches",i):]
    s=body(s,'holds_text','        self.clock.waiting.held(node,generation)')
    for a,b in [
        ('(now() - zero).max(0.)','ao_elapsed(now(),zero).unwrap()'),
        ('zero - offset','ao_base(zero,offset).unwrap()'),
        ('now() - self.clock.base','ao_base(now(),self.clock.base).unwrap()'),
        ('now() - start','ao_base(now(),start).unwrap()'),
        ('now() - base','ao_base(now(),base).unwrap()'),
        ('now - s.clock.base','ao_base(now,s.clock.base).unwrap()'),
        ('due <= elapsed','ao_due(due,elapsed).unwrap()'),
        ('s.clock.base + due','ao_deadline(s.clock.base,due).unwrap()'),
        ('let wait = (when - now).max(0.);',''),
        ('tolerance.max(wait / 10.)','ao_leeway(when,now,tolerance).unwrap()'),
        ('if s.clock.waiting.is_empty() {\n        return s.clock_to','if ao_route(4,true,!s.clock.waiting.is_empty()).unwrap()==2 {\n        return s.clock_to'),
        ('if s.clock.waiting.is_empty() {','if ao_route(3,true,!s.clock.waiting.is_empty()).unwrap()==2 {'),
        ('if let Some(at) = self.arrival() {','if let Some(at) = self.arrival().filter(|_|ao_route(1,true,!self.clock.waiting.is_empty()).unwrap()==1) {'),
        ('format!("unknown location {url}: {e:?}; open exact3:///")','crate::location_error(&url,e)'),
        ('format!("{verdict:?}; {remedy}")','crate::diagnostic(9,0,&crate::diagnostic(14,verdict as u64,"",""),remedy)'),
        ('format!("unknown native event kind {kind}")','crate::diagnostic(10,kind.into(),"","")'),
        ('format!("dialog acknowledgement {verdict:?}; acknowledge the applied revision")','crate::diagnostic(11,0,&crate::diagnostic(14,verdict as u64,"",""),"")'),
        ('"image size records and source arena must be present; report the shown source".into()','crate::diagnostic(12,0,"","")'),
        ('"image size source is outside its UTF-8 arena; report the shown source".into()','crate::diagnostic(13,0,"","")'),
        ('exact_engine_api::scroll_observation','scroll'),
        ('let posted = match arrival {','''let wake=match &arrival {
            Arrival::Wake(_)=>true,
            #[cfg(test)] Arrival::Interval(_)=>true,
            _=>false,
        };
        let posted = if ao_arrive(wake,false,clocked,false).unwrap()==0 {true} else {match arrival {'''),
        ('''        };
        if !clocked {
            self.error = error;
        }
        clocked && posted''','''        }};
        match ao_arrive(wake,true,clocked,posted).unwrap() {
            2=>{self.checkpoint(2);false}
            3=>false,4=>true,_=>unreachable!()
        }'''),
        ('accepted\n                .contains(&verdict)','ao_accept(operation,verdict as u32).unwrap()'),
        ('accepted: &[Verdict],','operation: u32,'),
        ('    base: f64,',''),
        ('self.clock.base = ao_base(zero,offset).unwrap();', 'self.clock.waiting.calibrate(ao_base(zero,offset).unwrap());'),
        ('self.clock.base = zero;', 'self.clock.waiting.calibrate(zero);'),
        ('s.clock.base = base;', 's.clock.waiting.calibrate(base);'),
        ('let now = (self.clock.now).ok_or("lend the host clock before opening a timed origin")?;', '''if ao_view(1,self.clock.now.is_some(),true).unwrap()==3 {
            return Err(crate::diagnostic(8,0,"",""))
        }
        let now=self.clock.now.unwrap();'''),
        ('if !s.started.engine.0.is_open() {','if ao_view(5,true,s.started.engine.0.is_open()).unwrap()==0 {'),
        ('if let Some((zero, Some(offset))) = opened {','''if ao_view(4,opened.is_some(),opened.is_some_and(|(_,v)|v.is_some())).unwrap()==4 {
            let (zero,offset)=opened.unwrap();
            let offset=offset.unwrap();'''),
        ('if let Some(emit) = emit {','if ao_view(2,emit.is_some(),true).unwrap()==1 { let emit=emit.unwrap();'),
        ('if out.is_null() {','if ao_view(2,!out.is_null(),true).unwrap()==0 {'),
        ('if count == 0 || nodes.is_null() {','if ao_view(3,!nodes.is_null(),count!=0).unwrap()==2 {'),
        ('self.post_released();','if ao_session(1,1,true).unwrap()==2 {self.post_released();}'),
        ('if engine.is_open() {','if ao_session(4,0,engine.is_open()).unwrap()==1 {'),
        ('if !engine.is_open() {','if ao_session(4,0,engine.is_open()).unwrap()==0 {'),
        ('std::str::from_utf8(bytes).map_err(|e| format!("{e}; supply UTF-8"))','''let v=ao_read(bytes).unwrap();
    if v==bytes.len() as u64 {return Ok(std::str::from_utf8(bytes).unwrap())}
    Err(crate::diagnostic(7,v,"",""))'''),
        ('Ok(exact_apple_session::strip_app_scheme(url))','''if !ao_scheme(url.as_bytes()).unwrap() {return Ok(std::borrow::Cow::Borrowed(url))}
    let mut size=128;
    loop {
        let mut scratch=vec![0;size];
        let mut dst=vec![0;size];
        let n=ea_location_of(url.as_bytes(),&mut scratch,&mut dst).unwrap();
        if n>=0 {
            dst.truncate(n as usize);
            return Ok(std::borrow::Cow::Owned(String::from_utf8(dst).unwrap()));
        }
        assert!(size < u32::MAX as usize, "location exceeds provider arena");
        size=size.saturating_mul(2).min(u32::MAX as usize);
    }'''),
        ('let Some(kind) = exact_scene::NativeEvent::of(kind) else {','if !ao_native(kind).unwrap() {'),
        ('let value = match read(bytes, len) {','let kind=exact_scene::NativeEvent::of(kind).unwrap();\n    let value = match read(bytes, len) {'),
        ('if n == 0 {','let action=ao_images(n as u64,!records.is_null(),!arena.is_null(),len as u64).unwrap();\n    if action==0 {'),
        ('if records.is_null() || (arena.is_null() && len != 0) {','if action==2 {'),
        ('''let Some(source) = bytes
            .get(r.source_offset as usize..)
            .and_then(|b| b.get(..r.source_count as usize))
            .and_then(|b| std::str::from_utf8(b).ok())
        else {''','''let loan=bytes.get(r.source_offset as usize..)
            .and_then(|b|b.get(..r.source_count as usize)).unwrap_or_default();
        if !ao_image(loan,bytes.len() as u64,r.source_offset,r.source_count).unwrap() {'''),
        ('decoded.push(exact_image_api::ImageSize {','''let source=std::str::from_utf8(loan).unwrap();
        decoded.push(exact_image_api::ImageSize {''')]:
        s=replace(s,a,b)
    s=replace(s,'self.clock.base','self.clock.waiting.base()')
    s=replace(s,'s.clock.base','s.clock.waiting.base()',2)
    # The adapter sends an operation id. Acceptance is decided only in K.
    import re
    s=replace(s,'    error: String,\n    output: String,','''    #[cfg(test)]
    error: String,
    #[cfg(not(any(test, feature = "timer")))]
    pending: Queue,
    output: Vec<u8>,''')
    s=replace(s,'            error: String::new(),\n            output: String::new(),','''            #[cfg(test)]
            error: String::new(),
            #[cfg(not(any(test, feature = "timer")))]
            pending: Queue::default(),
            output: Vec::new(),''')
    s=replace(s,'let error = std::mem::take(&mut self.error);','self.checkpoint(u32::from(!clocked));')
    s=replace(s,'s.output = std::mem::take(&mut s.error);','''s.output = s.error_bytes(true);
    #[cfg(test)]
    s.observe_error();''')
    s,n=re.subn(r'\b(self|s)\.error = (.+);',r'\1.note(\2);',s)
    assert n==7,n
    actions=iter(range(1,11))
    s,count=re.subn(r'&\[Verdict::[A-Za-z, :]+\]',lambda _:str(next(actions)),s)
    assert count==10
    s=replace(s,'fn verdict(','fn dispatch_verdict(')
    s=replace(s,'.verdict(','.dispatch_verdict(',10)
    i=s.index('                if matches!(')
    j=s.index('            }\n            true',i)
    s=s[:i]+'''                let action=dialog_action(cmd.action);
                if action!=0 { receive(context,cmd.target,action==1); }
'''+s[j:]
    s=replace(s,'self.prune();','if ao_session(2,1,true).unwrap()==3 {self.prune();}',3)
    p.write_text(s+'\nuse crate::k::*;\n'+Path('oracle/adapter/queue.rs').read_text())
