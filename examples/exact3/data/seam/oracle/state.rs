use super::*;
use presence::Occupancy;
use std::sync::{Arc, Mutex};

fn store_trace(
    policy: &str,
    initial: Option<&str>,
    said: Option<Occupancy>,
    op: u32,
    capable: bool,
) {
    let spec = format!("secret.keep token{policy}");
    let mut snapshot = vec![];
    if let Some(v) = initial {
        snapshot.push(("token".into(), v.as_bytes().to_vec()))
    }
    if let Some(v) = said {
        snapshot.push((
            format!("{}token", Store::PRESENCE),
            v.word().as_bytes().to_vec(),
        ))
    }
    let mut s = Store::new(&spec, snapshot);
    s.set_presence_capable(capable);
    let mut expected = vec![];
    let mut checkpoint = None;
    for step in 0..6 {
        let mut status = 0;
        if step == 1 {
            checkpoint = Some(s.checkpoint());
        }
        if (2..=3).contains(&step) {
            let result = match op {
                1 => s.set("token", "new"),
                2 => s.forget("token"),
                3 => s.set_durable("token", "new"),
                4 => s.forget_durable("token"),
                _ => panic!(),
            };
            if let Err(e) = result {
                assert!(matches!(e, StoreError::NotSupported(_)));
                status = 3
            }
        }
        if step == 4 {
            s.restore(checkpoint.take().unwrap())
        }
        if step == 5 {
            status = match s.read("token") {
                Ok(Some(_)) => 0,
                Ok(None) => 1,
                Err(StoreError::Locked(_)) => 2,
                _ => panic!(),
            };
        }
        let occ = s.occupancy("token").map_or(0, |v| v as u8 + 1);
        let val = s
            .snapshot()
            .into_iter()
            .find(|(k, _)| k == "token")
            .map_or(0, |(_, b)| b.len());
        let writes = s.writes();
        let durable = writes.last().is_some_and(|w| w.durable);
        let n = writes
            .last()
            .and_then(|w| w.value.as_ref())
            .map_or(0, Vec::len);
        expected.extend([
            status,
            occ,
            writes.len() as u8,
            s.revision() as u8,
            s.copied_bytes().try_into().unwrap(),
            val as u8,
            durable as u8,
            n as u8,
        ]);
    }
    let arg = said.map_or(0, |o| 4 * (1 + o as u32)) + 256 * u32::from(initial.is_some());
    println!("seam_test_store(spec: {},name: {},value: {},arg: {arg},op: {op},capable: {capable},expected: {})",lit(spec),lit("token"),lit(initial.unwrap_or("")),lit(expected));
}

fn socket_trace(mode: u32, kind: u32, code: u16, size: usize, buffer: u64, ticket: u64) {
    let mut s = Store::new("", []);
    s.set_socket_open(vec![(3, 9)]);
    s.set_socket_buffered(vec![(3, buffer)]);
    s.set_socket_call(match mode {
        0 => SocketCall::None,
        1 => SocketCall::Mutation,
        _ => SocketCall::Mapper(Socket::new(3, 9)),
    });
    let socket = Socket::new(3, ticket);
    let result = match kind {
        0 => socket.send_text(&mut s, &"x".repeat(size)),
        1 => socket.send_binary(&mut s, &vec![0; size]),
        _ => socket.close(&mut s, code, &"x".repeat(size)),
    };
    let answer = match result {
        Ok(()) => 0,
        Err(e) => {
            let why = e.to_string();
            if why.starts_with("InvalidAccess") {
                1
            } else if why.starts_with("Syntax") {
                2
            } else if why.contains("mapper sends") {
                4
            } else if why.contains("sends only") {
                5
            } else if why.contains("not open") {
                6
            } else if why.contains("buffer") {
                9
            } else if why.contains("exceeds 1 MiB") {
                8
            } else {
                panic!("{why}")
            }
        }
    };
    let sticky = s.end_socket_call(Ok(())).is_err();
    println!("seam_test_socket(code: {code},mode: {mode},kind: {kind},size: {size},buffer: {buffer},ticket: {ticket},answer: {answer},sticky: {sticky})");
}

fn outcome(v: Outcome) {
    let (kind, a, n, text) = match &v {
        Outcome::Storage(bytes) => (0, 0, bytes.len(), ""),
        Outcome::Surface(SurfaceOutcome::Captured(bytes)) => (1, 0, bytes.len(), ""),
        Outcome::Surface(SurfaceOutcome::Restored) => (2, 0, 0, ""),
        Outcome::Response(r) => (3, r.status as usize, r.body.len(), ""),
        Outcome::Message(m) => (4, m.coalesced as usize, m.data.len(), ""),
        Outcome::Messages(m) => (5, m.len(), m.iter().map(|m| m.data.len()).sum(), ""),
        Outcome::Closed { code, reason, .. } => (6, *code as usize, 0, reason.as_str()),
        Outcome::Failed { kind, message } => (7, *kind as usize, 0, message.as_str()),
    };
    bytes(format!("seam_request_summary(kind: {kind},a: {a},n: {n},text: {},edit dst: buf.as_mut_slice())",lit(text)),v.summary().as_bytes());
}

fn replies(many: bool, messages: &[&str], send: bool) {
    let seen = Arc::new(Mutex::new(vec![]));
    let counter = seen.clone();
    let deliver = move |v: Outcome| counter.lock().unwrap().push(v);
    let mut reply = if many {
        Reply::stream(deliver)
    } else {
        Reply::new(deliver)
    };
    let mut events = vec![];
    let mut actions = vec![];
    for &text in messages {
        let before = seen.lock().unwrap().len();
        reply.message(Message {
            data: text.into(),
            ..Default::default()
        });
        events.push(0);
        actions.push((seen.lock().unwrap().len() - before) as u8);
    }
    let before = seen.lock().unwrap().len();
    if send {
        reply.send(Outcome::Failed {
            kind: FailureKind::Network,
            message: "closed".into(),
        })
    } else {
        drop(reply)
    }
    events.push(if send { 1 } else { 2 });
    actions.push((seen.lock().unwrap().len() - before) as u8 * if send { 1 } else { 2 });
    println!(
        "seam_test_reply(mode: {},events: {},actions: {})",
        if many { 2 } else { 1 },
        lit(events),
        lit(actions)
    );
    for v in std::mem::take(&mut *seen.lock().unwrap()) {
        outcome(v)
    }
}

pub fn harvest() {
    for (policy, v, marker) in [
        ("", None, None),
        ("", Some(""), None),
        ("", Some("kept"), None),
        ("", Some("new"), None),
        (" user-presence", None, None),
        (" user-presence optional", None, None),
        (" user-presence optional", Some("kept"), None),
        (" user-presence", None, Some(Occupancy::Locked)),
        (" user-presence", None, Some(Occupancy::Pending)),
        (" user-presence", Some("plaintext-leak"), None),
        (
            " user-presence optional",
            Some("secret-1"),
            Some(Occupancy::Locked),
        ),
    ] {
        for op in 1..=4 {
            for capable in [false, true] {
                store_trace(policy, v, marker, op, capable)
            }
        }
    }
    for mode in 0..3 {
        for (kind, code, n, buf, ticket) in [
            (0, 0, 4, 0, 9),
            (1, 0, 4, 0, 8),
            (2, 1000, 123, 0, 9),
            (2, 3000, 124, 0, 9),
            (2, 1001, 0, 0, 9),
            (0, 0, 4, 1048573, 9),
            (1, 0, 1048577, 0, 9),
        ] {
            socket_trace(mode, kind, code, n, buf, ticket);
        }
    }
    let identity = ModuleIdentity::default();
    let old = identity.instance();
    let before = old.strong_count();
    identity.retire("gone".into());
    let fresh = identity.instance();
    println!(
        "seam_test_retire(message: {},before: {before},after: {},fresh: {})",
        lit(old.failure().unwrap()),
        old.strong_count(),
        fresh.strong_count()
    );
    for i in [0, 1, 9, 10, 4294967295, usize::MAX] {
        for (kind, target) in [
            Target::Resource(i),
            Target::Mutation(i),
            Target::Sent(i, i as u64),
        ]
        .into_iter()
        .enumerate()
        {
            bytes(format!("seam_source_target(kind: {kind},index: {i},send: {i},edit dst: buf.as_mut_slice())"),target.text().as_bytes());
        }
    }
    for (status, n) in [(200, 0), (404, 5), (u16::MAX, 70000)] {
        outcome(Outcome::Response(Response {
            status,
            headers: vec![],
            body: vec![0; n],
        }));
        outcome(Outcome::Storage(vec![1; n]));
        outcome(Outcome::Surface(SurfaceOutcome::Captured(vec![2; n])));
    }
    for kind in [
        FailureKind::Network,
        FailureKind::Refused,
        FailureKind::Unsupported,
        FailureKind::Aborted,
        FailureKind::Timeout,
        FailureKind::NotFound,
    ] {
        outcome(Outcome::Failed {
            kind,
            message: "no".into(),
        });
    }
    outcome(Outcome::Failed {
        kind: FailureKind::Timeout,
        message: "é".repeat(201),
    });
    replies(true, &["a", "bb"], true);
    replies(true, &[""], false);
    replies(false, &["", ""], false);
}
