// @exact_session_scrolled
let s=&mut *raw.cast::<Session>();
let (record,value)=crate::session_k::scroll(session,publication_generation,*target,offset,maximum,completed);
let posted=s.post(Event::Observed{record,value});
match crate::k::ai_session(0,posted).unwrap() {
    0=>false, 1=>exact_session_run(raw), _=>unreachable!(),
}
// @exact_session_scroll_quiet
let s=&mut *raw.cast::<Session>();
let interval=s.engine().ok().and_then(|e|e.engine.scroll_quiet_interval(node));
if crate::k::ai_session(1,interval.is_some()).unwrap()==0 {return false}
(*min,*max)=interval.unwrap();
true
// @exact_session_scroll_interactive
let s=&mut *raw.cast::<Session>();
let engine=s.engine();
if crate::k::ai_session(2,engine.is_ok()).unwrap()!=0 {
    engine.unwrap().engine.set_scroll_interactive(active);
}
// @exact_session_take_renewed
let s=&mut *raw.cast::<Session>();
let engine=s.engine();
if crate::k::ai_session(3,engine.is_ok()).unwrap()==0 {return}
for id in engine.unwrap().engine.take_renewed_views() {emit(context,id)}
// @exact_session_live_clock
let s=&mut *raw.cast::<Session>();
let r=s.engine().and_then(|e|{
    let v=e.engine.live_clock(Box::new(move || now()));
    match crate::k::ai_clock(v as u32).unwrap() {
        true=>Ok(()),
        false=>Err(format!("live clock {v:?}; lend the clock after the session opens")),
    }
});
s.record(r)
// @exact_session_wake
let s=&mut *raw.cast::<Session>();
let deadline=s.engine().ok().and_then(|e|e.engine.deadline());
let mut delta=[0u64;1];
let post=crate::k::ai_interval(deadline.is_some(),deadline.map_or(0.,|d|d.now_ms),now,&mut delta).unwrap();
if !post {return true}
let posted=s.post(Event::Clock{by_ms:Some(f64::from_bits(delta[0]))});
match crate::k::ai_session(0,posted).unwrap() {
    0=>false,1=>exact_session_run(raw),_=>unreachable!(),
}
// @run_canvas_turn
let settle=session.settler();
let loaded=session.engine()?;
let before=loaded.engine.next_turn_index();
let verdict=loaded.run();
let recorded=crate::k::ai_recorded(before,loaded.engine.next_turn_index()).unwrap();
if recorded { settle(loaded); }
Ok((verdict,recorded))
// @exact_canvas_wake
let s=&mut *raw.cast::<Session>();
*ran=false;
loop {
    let (v,did)=match run_canvas_turn(s) {
        Ok(result)=>result, Err(error)=>return s.record(Err(error)),
    };
    *ran|=did;
    match crate::k::ai_turn(v as u32,true).unwrap(){
        3=>continue,
        4=>break,
        0=>return s.record(Err(format!("turn {v:?}; inspect the engine record"))),
        _=>unreachable!(),
    }
}
let mut v=match s.engine(){
    Ok(e)=>e.engine.post_deadline(*token,now), Err(error)=>return s.record(Err(error)),
};
let mut step=crate::k::ai_wake(v as u32,true).unwrap();
if step==3 {
    match run_canvas_turn(s) {
        Ok((result,did))=>{ *ran|=did; v=result; }
        Err(error)=>return s.record(Err(error)),
    }
    step=crate::k::ai_wake(v as u32,false).unwrap();
}
match step {
    2=>true, 1=>s.record(Ok(())),
    0=>s.record(Err(format!("wake {v:?}; inspect the clock input and queue"))),
    _=>unreachable!(),
}
