use super::*;

pub(super) enum Measurement {
    Basic(Option<Measure>),
    Styled(StyledMeasure),
}
impl From<Option<Measure>> for Measurement {
    fn from(x: Option<Measure>) -> Self {
        Self::Basic(x)
    }
}
impl From<StyledMeasure> for Measurement {
    fn from(x: StyledMeasure) -> Self {
        Self::Styled(x)
    }
}

pub(super) unsafe fn construct(
    tag: u32,
    plan: (*const u8, usize),
    id: u64,
    v: Viewport,
    m: Measurement,
    links: *mut c_void,
) -> *mut c_void {
    let registry = links
        .cast::<exact_apple_session::links::Registry>()
        .as_ref();
    let open = k::aim_open(
        registry.is_some(),
        registry.is_some_and(|r| r.open_at_creation),
    )
    .unwrap();
    let create = || {
        let mut last = 0;
        let mut output: Option<Result<CoreEngine, String>> = None;
        loop {
            last =
                k::aim_constructor(tag, last, output.as_ref().is_some_and(Result::is_ok)).unwrap();
            output = Some(match last {
                1 => {
                    let Measurement::Basic(cb) = m else {
                        unreachable!()
                    };
                    captured::unstyled_engine(plan, id, v, cb, links)
                }
                2 => {
                    let Measurement::Styled(cb) = m else {
                        unreachable!()
                    };
                    captured::styled_engine(plan, id, v, cb, links)
                }
                #[cfg(exact_native)]
                3 => captured::select_dialog_carrier(output.take().unwrap().unwrap()),
                4 => captured::select_back_guard_carrier(output.take().unwrap().unwrap()),
                5 | 6 => return output.unwrap(),
                _ => unreachable!(),
            });
        }
    };
    ImageSession::build_with_open(id, create, Some(open))
        .map_or(ptr::null_mut(), ImageSession::into_raw)
}

pub(super) unsafe fn take(raw: *mut c_void, tag: u32) -> *mut c_void {
    let s = &mut *raw.cast::<ImageSession>();
    match k::aim_publication(tag).unwrap() {
        1 => s.take(false),
        2 => s.take(true),
        #[cfg(feature = "reports")]
        3 => s.take_paired(false),
        #[cfg(feature = "reports")]
        4 => s.take_paired(true),
        _ => unreachable!(),
    }
}

pub(super) unsafe fn finish(raw: *mut c_void, ack: Acknowledgement, tag: u32) -> bool {
    let s = &mut *raw.cast::<ImageSession>();
    let result = s.base.engine().map(|e| match tag {
        1 => s.images.acknowledge(&mut e.engine, ack),
        2 => s.images.refuse(&mut e.engine, ack),
        _ => unreachable!(),
    });
    let live = result.is_ok();
    let v = result.unwrap_or(Verdict::Ended);
    match k::aim_finish_entry(tag, v as u32, live).unwrap() {
        1 => s.base.record_acknowledgement(Ok(())),
        2 => s.base.record(Ok(())),
        5 => s.base.record_acknowledgement(Err(message(5, v))),
        6 => s.base.record(Err(message(6, v))),
        _ => unreachable!(),
    }
}

#[cfg(exact_native)]
pub(super) unsafe fn dialogs(
    raw: *mut c_void,
    ack: Acknowledgement,
    context: *mut c_void,
    receive: extern "C" fn(*mut c_void, u32, bool),
) -> bool {
    let s = &mut *raw.cast::<ImageSession>();
    let result = s
        .base
        .engine()
        .map(|e| s.images.acknowledge_dialogs(&mut e.engine, ack));
    let v = match &result {
        Ok(Err(v)) => *v,
        _ => Verdict::Accepted,
    };
    let completed = match k::aim_finish_entry(3, v as u32, result.is_ok()).unwrap() {
        3 => deliver(result.unwrap().unwrap(), context, receive),
        7 => Err(message(7, v)),
        8 => Err(result.err().unwrap()),
        _ => unreachable!(),
    };
    s.base.record_acknowledgement(completed)
}

#[cfg(exact_native)]
pub(super) unsafe fn field(
    raw: *mut c_void,
    tag: u32,
    target: Target,
    shown: ShownIdentity,
    bytes: *const u8,
    len: usize,
    captured: bool,
    queued: &mut bool,
) -> bool {
    let s = &mut *raw.cast::<ImageSession>();
    *queued = false;
    let mut last = 0;
    let mut flag = false;
    let mut text = None;
    let mut error = None;
    let mut verdict = Verdict::Idle;
    loop {
        last = k::aim_field_step(tag, last, error.is_none(), flag, verdict as u32).unwrap();
        match last {
            1 => match read(bytes, len) {
                Ok(t) => text = Some(t),
                Err(e) => error = Some(e),
            },
            2 => flag = admission::same(s.pending.shown(), shown),
            3 => flag = s.accepts_shown_target(target),
            4 => match s.base.engine() {
                Ok(e) => verdict = e.post(Event::Submit { target }),
                Err(e) => error = Some(e),
            },
            5 => {
                flag = s
                    .images
                    .producer
                    .snapshot()
                    .field_accepts_submit(target.node)
            }
            6 => {
                // K can settle privacy at capture, before consulting the snapshot.
                flag = k::aim_secure(true, captured, false, false).unwrap()
                    || s.shown_field_secure(target);
            }
            7 => {
                *queued = s.post_pending(Event::Back, |_| {
                    Pending::Shown(shown, target, Event::Submit { target }, false)
                });
                return *queued;
            }
            8 | 9 => {
                let event = Event::Text {
                    node: target.node,
                    text: text.unwrap().into(),
                };
                *queued = s.post_pending(event, |event| {
                    Pending::Shown(shown, target, event, last == 9)
                });
                return *queued;
            }
            10 => return true,
            11 => return s.base.record(Err(error.unwrap())),
            12 => return s.base.record(Err(message(8, verdict))),
            _ => unreachable!(),
        }
    }
}

#[cfg(any(not(feature = "shown-archive"), feature = "reports", test))]
pub(super) fn flush(
    s: &mut ImageSession,
    dispatch: Option<Dispatch>,
    alert: bool,
    same: bool,
    ran: &mut bool,
) -> Result<u32, String> {
    let mut drained = None;
    loop {
        let op = k::aim_flush(
            alert,
            same,
            drained.is_some(),
            drained.as_ref().is_some_and(Result::is_ok),
        )
        .unwrap();
        match op {
            1 => drained = Some(s.drain::<0>(dispatch, ran)),
            2..=4 => return Ok(op),
            5 => return Err(drained.unwrap().unwrap_err()),
            _ => unreachable!(),
        }
    }
}

#[cfg(exact_native)]
pub(super) fn deliver(
    commands: Vec<DialogCommand>,
    context: *mut c_void,
    receive: extern "C" fn(*mut c_void, u32, bool),
) -> Result<(), String> {
    let mut modal = vec![0; commands.len()];
    let mut reason = [0u8; 96];
    let mut start = 0;
    let len = loop {
        let end = start + (commands.len() - start).min(65536);
        let actions: Vec<_> = commands[start..end]
            .iter()
            .map(|c| c.action as u32)
            .collect();
        let len = k::aim_dialog_list(&actions, &mut modal[start..end], &mut reason).unwrap();
        if len != 0 || end == commands.len() {
            break len;
        }
        start = end;
    };
    if len == 0 {
        for (command, flag) in commands.iter().zip(modal) {
            receive(context, command.target, flag != 0);
        }
        Ok(())
    } else {
        Err(String::from_utf8(reason[..len as usize].to_vec()).unwrap())
    }
}
