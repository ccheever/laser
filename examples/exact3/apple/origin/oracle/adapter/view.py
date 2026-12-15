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
            2=>{self.error=error;false}
            3=>false,4=>true,_=>unreachable!()
        }'''),
        ('accepted\n                .contains(&verdict)','''ao_verdict(match accepted {
                [Verdict::Queued]=>1,
                [Verdict::Accepted,Verdict::Idle]=>2,
                [Verdict::Accepted,Verdict::Idle,Verdict::Dropped]=>3,
                [Verdict::Accepted]=>0,_=>unreachable!(),
            },verdict as u32).unwrap()'''),
        ('self.post_released();','if ao_session(1,1,true).unwrap()==2 {self.post_released();}'),
        ('if engine.is_open() {','if ao_session(4,0,engine.is_open()).unwrap()==1 {'),
        ('if !engine.is_open() {','if ao_session(4,0,engine.is_open()).unwrap()==0 {'),
        ('std::str::from_utf8(bytes).map_err(|e| format!("{e}; supply UTF-8"))','''let v=ao_read(bytes).unwrap();
    if v==bytes.len() as u64 {return Ok(std::str::from_utf8(bytes).unwrap())}
    let pos=v as u32;
    let n=v>>32;
    if n==0 {Err(format!("incomplete utf-8 byte sequence from index {pos}; supply UTF-8"))}
    else {Err(format!("invalid utf-8 sequence of {n} bytes from index {pos}; supply UTF-8"))}'''),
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
        size*=2;
    }'''),
        ('let Some(kind) = exact_scene::NativeEvent::of(kind) else {','if !ao_native(kind).unwrap() {'),
        ('let value = match read(bytes, len) {','let kind=exact_scene::NativeEvent::of(kind).unwrap();\n    let value = match read(bytes, len) {'),
        ('if n == 0 {','let action=ao_images(n as u64,!records.is_null(),!arena.is_null(),len as u64).unwrap();\n    if action==0 {'),
        ('if records.is_null() || (arena.is_null() && len != 0) {','if action==2 {'),
        ('''let Some(source) = bytes
            .get(r.source_offset as usize..)
            .and_then(|b| b.get(..r.source_count as usize))
            .and_then(|b| std::str::from_utf8(b).ok())
        else {''','''if !ao_image(bytes,r.source_offset,r.source_count).unwrap() {'''),
        ('decoded.push(exact_image_api::ImageSize {','''let source=std::str::from_utf8(&bytes[r.source_offset as usize..][..r.source_count as usize]).unwrap();
        decoded.push(exact_image_api::ImageSize {''')]:
        s=replace(s,a,b)
    i=s.index('                if matches!(')
    j=s.index('            }\n            true',i)
    s=s[:i]+'''                let action=ao_dialog(match cmd.action {
                    exact_engine_api::DialogAction::ShowModal=>1,
                    exact_engine_api::DialogAction::Close=>2,
                    _=>0,
                }).unwrap();
                if action!=0 { receive(context,cmd.target,action==1); }
'''+s[j:]
    s=replace(s,'self.prune();','if ao_session(2,1,true).unwrap()==3 {self.prune();}',3)
    p.write_text(s+'\nuse crate::k::*;\n'+Path('oracle/adapter/queue.rs').read_text())
