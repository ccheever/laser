// Each fragment is the body for the original signature. A numbered
// completion selects the next engine operation or terminal publication.
// @exact_links_create
let mut links=ArchiveRegistry::default();
links.open_at_creation=crate::json_k::apple_links_create(false).unwrap()&1!=0;
links.into_raw()
// @exact_links_create_deferred
let mut links=ArchiveRegistry::default();
links.open_at_creation=crate::json_k::apple_links_create(true).unwrap()&1!=0;
links.into_raw()
// @exact_links_lists
crate::session_k::select(&mut *raw.cast::<ArchiveRegistry>(),5)
// @exact_links_list_seek
crate::session_k::select(&mut *raw.cast::<ArchiveRegistry>(),6)
// @arm
let mut pair = [0u64; 2];
let ok = crate::k::ai_arm(
    deadline.is_some(),
    deadline.map_or(0., |d| d.at_ms),
    deadline.map_or(0., |d| d.tolerance_ms),
    now,
    &mut pair,
).unwrap();
ok.then(|| (f64::from_bits(pair[0]), f64::from_bits(pair[1])))
// @run_recorded
let before = loaded.engine.next_turn_index();
let verdict = run(loaded);
let recorded = crate::k::ai_recorded(before, loaded.engine.next_turn_index()).unwrap();
if recorded {
    settle(loaded);
}
(verdict, recorded)
// @drain
loop {
    let (v, recorded) = run_captured(session, Engine::run)?;
    *ran=crate::k::ai_ran(*ran,recorded).unwrap();
    match crate::k::ai_turn(v as u32, true).unwrap() {
        4 => return Ok(()),
        3 => continue,
        0 => return Err(format!("turn {v:?}; inspect the engine record")),
        _ => unreachable!(),
    }
}
// @run_wake
let mut v = match session.engine() {
    Ok(e) => e.engine.post_deadline(arm, now),
    Err(error) => return session.record(Err(error)),
};
let mut step = crate::k::ai_wake(v as u32, true).unwrap();
if step == 3 {
    match run_captured(session, Engine::run) {
        Ok((result, recorded)) => {
            *ran=crate::k::ai_ran(*ran,recorded).unwrap();
            v = result;
        }
        Err(error) => return session.record(Err(error)),
    }
    step = crate::k::ai_wake(v as u32, false).unwrap();
}
match step {
    2 => true,
    1 => session.record(Ok(())),
    0 => session.record(Err(format!("wake {v:?}; inspect the clock input and queue"))),
    _ => unreachable!(),
}
// @run_shown
let session = &mut *raw.cast::<Session<$e>>();
*ran = false;
match run_captured(session, Engine::run) {
    Ok((v, recorded)) => match crate::k::ai_turn(v as u32, false).unwrap() {
        2 => true,
        1 => {
            *ran = recorded;
            session.record(Ok(()))
        }
        0 => {
            *ran = recorded;
            session.record(Err(format!("turn {v:?}; inspect the engine record")))
        }
        _ => unreachable!(),
    },
    Err(error) => session.record(Err(error)),
}
// @post_shown
*queued = false;
let v = match session.engine() {
    Ok(e) => e.engine.post_shown(shown, target.revision, target.generation, input),
    Err(error) => return session.record(Err(error)),
};
match crate::k::ai_post_shown(v as u32).unwrap() {
    1 => {
        *queued = true;
        session.record(Ok(()))
    }
    2 => true,
    0 => session.record(Err(format!("post shown {v:?}; check the displayed target and queue"))),
    _ => unreachable!(),
}
// @exact_armed_deadline_same
crate::k::ai_same_arm((*first).construction == (*second).construction,
                      (*first).owner, (*second).owner).unwrap()
// @deliver_dialog_commands
let tags = commands.iter().map(|c| c.action as u32).collect::<Vec<_>>();
let mut flags = vec![0; tags.len()];
if !crate::k::ai_dialog(&tags, &mut flags).unwrap() {
    return Err("dialog acknowledgement returned a popover action; publish ShowModal or Close".into());
}
for (c, flag) in commands.into_iter().zip(flags) {
    receive(context, c.target, flag != 0);
}
Ok(())
// @lend
let result = session.engine().and_then(|e| {
    let v=e.engine.live_clock(Box::new(move || unsafe { now() }));
    if crate::k::ai_clock(v as u32).unwrap() { Ok(()) }
    else { Err(format!("live clock {v:?}; select a live clock when building the session")) }
});
session.record(result)
// @prepare_window
#[cfg(exact_native)]
let engine = select_dialog_carrier(engine)?;
let url=match crate::k::ai_open(initial.is_some(),open_default).unwrap() {
    0=>None, 1=>Some("/"), 2=>initial, _=>unreachable!(),
};
Session::prepare_with_url(engine,url)
// @exact_clock_shown_field_verdict
let session=&mut *raw.cast::<FieldSession>();
let Ok(loaded)=session.engine() else {return false};
let mut found=0;
for turn in loaded.engine.call_turn_heads(*cursor as u64) {
    *cursor=usize::try_from(turn.index).unwrap().checked_add(1).unwrap();
    let fields=match turn.cause {
        Cause::Event(Event::Observed{record,..})=>(true,record.interaction,
            record.kind==exact_scene::Observed::Value as u32,
            record.phase==exact_scene::Phase::Completed as u32),
        _=>(false,0,false,false)
    };
    found=crate::k::ai_head(fields.0,fields.1,interaction,fields.2,fields.3,turn.verdict as u32).unwrap();
    if found!=0 {break}
}
if found==0 {return false}
*accepted=found==2;
session.finish_reading_turns();
true
// @capture_shown
let loaded=session.engine();
if crate::k::ai_token(false,loaded.is_ok()).unwrap()==0 {return ptr::null_mut()}
Box::into_raw(Box::new(loaded.unwrap().engine.shown_identity()))
// @deadline
let next=session.engine().ok().and_then(|e|e.engine.armed_deadline());
if crate::k::ai_issue(next.is_some(),true,true,true).unwrap()==0 {return ptr::null_mut()}
let arm=next.unwrap();
(*when,*leeway)=crate::entries::arm(Some(arm.time),now).unwrap();
Box::into_raw(Box::new(arm))
// @exact_armed_deadline_release
if crate::k::ai_token(true,!raw.is_null()).unwrap()==2 {drop(Box::from_raw(raw))}
// @carrier_open_kept
let s=&mut *raw.cast::<Session<$e>>();
let original=if url.is_null(){&[][..]} else {slice::from_raw_parts(url,url_len)};
let Some(path)=crate::session_k::location(original) else {return false};
let data=if crate::k::ai_kept(!kept.is_null(),kept_len as u64).unwrap() {
    slice::from_raw_parts(kept,kept_len)
} else {&[]};
let settle=s.settler();
let result=s.engine().and_then(|e| {
    e.open_kept(&path,data).map_err(|err| {
        let original=if original.is_empty(){"/"}else{std::str::from_utf8(original).unwrap()};
        format!("unknown location {original}: {err:?}; open exact3:///")
    })?;
    settle(e);
    Ok(())
});
s.record(result)
