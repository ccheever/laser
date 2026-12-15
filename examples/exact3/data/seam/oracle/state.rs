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
            u8::try_from(writes.len()).unwrap(),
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
        2 => socket.close(&mut s, code, &"x".repeat(size)),
        _ => socket.send(&mut s,SocketOp::End{connection:4}),
    };
    let detail=result.as_ref().err().map(ToString::to_string);
    let answer = match result {
        Ok(()) => 0,
        Err(e) => {
            let why = e.to_string();
            if why.starts_with("InvalidAccess") {
                1
            } else if why.starts_with("Syntax") {
                2
            } else if why.contains("handle sends") {
                3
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
    if let Some(why)=detail {
        bytes(format!("seam_store_socket_error(status: {answer},mapper: {},edit dst: buf.as_mut_slice())",mode==2),why.as_bytes());
    }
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
        actions.push(u8::try_from(seen.lock().unwrap().len() - before).unwrap());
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
    actions.push(u8::try_from(seen.lock().unwrap().len() - before).unwrap() * if send { 1 } else { 2 });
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
    let mut vault=Store::new("secret.keep token user-presence optional\nsecret.keep key user-presence\nsecret.keep plain",[("token".to_owned(),b"ok".to_vec()),("plain".to_owned(),b"value".to_vec())]);
    let grants=["token".to_owned()];
    let marker=format!("{}token",Store::PRESENCE);
    bytes(format!("seam_store_presence_key(name: {},edit dst: buf.as_mut_slice())",lit("token")),marker.as_bytes());
    for enabled in [false,true] {
        vault.set_presence_capable(enabled);
        let rows=vault.call_snapshot(&grants);
        let raw=rows.iter().find(|(n,_)|n==Store::PRESENCE).map(|r|r.1.as_slice()).unwrap_or_default();
        bytes(format!("seam_store_presence_capability(enabled: {enabled},edit dst: buf.as_mut_slice())"),raw);
        println!("seam_store_presence_capable({})=={}",lit(raw),vault.presence_capable());
        for (k,_) in vault.snapshot(){
            println!("seam_test_presence_select(name: {},selected: {})",lit(&k),rows.iter().any(|(n,_)|*n==k));
        }
    }
    for (locked,error) in [(true,StoreError::Locked("key".into())),(false,StoreError::NotSupported("key".into()))]{
        let e=DataError::from(error);
        bytes(format!("seam_store_presence_message(name: {},locked: {locked},edit dst: buf.as_mut_slice())",lit("key")),e.to_string().as_bytes());
    }
    vault.adopt_occupancy("key",Occupancy::Locked,||None);
    for k in ["key","token","other"]{
        let occ=vault.occupancy(k).map_or(0,|o|o as u32+1);
        println!("seam_store_presence_locked(granted: {},occ: {occ})=={}",k!="other",vault.locked(k));
    }
    let _=vault.get("key");
    for _ in 0..2 {
        let latch=vault.take_locked_read();
        let call=format!("seam_store_presence_take(present: {},name: {},edit dst: buf.as_mut_slice())",latch.is_some(),lit("key"));
        if let Some(text)=latch{bytes(call,text.as_bytes());}else{println!("{call}==SEAM_NONE");}
    }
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
    for mode in [1,2] {
        let mut s=Store::new("",[]);
        let sock=Socket::new(3,9);
        s.set_socket_open(vec![(4,9),(3,9)]);
        let call=if mode==2 {SocketCall::Mapper(sock)}else{SocketCall::Mutation};
        s.set_socket_call(call);
        assert_eq!(s.socket_call(),call);
        assert_eq!(s.socket().is_some(),mode==2);
        assert_eq!(s.socket_open(),&[(4,9),(3,9)]);
        assert_eq!(sock.resource(),3);
        assert_eq!(sock.ticket(),9);
        sock.send_text(&mut s,"a").unwrap();
        sock.send_binary(&mut s,&[0,255]).unwrap();
        assert_eq!(sock.buffered_amount(&s),3);
        for _ in 2..256 {sock.send_text(&mut s,"").unwrap();}
        let e=sock.send_text(&mut s,"").unwrap_err().to_string();
        assert_eq!(s.staged_sockets().len(),256);
        assert_eq!(s.socket_overload().is_some(),mode==2);
        bytes(format!("seam_store_socket_error(status: 7,mapper: {},edit dst: buf.as_mut_slice())",mode==2),e.as_bytes());
        println!("seam_test_socket_limit(mode: {mode},count: {},sticky: {})",s.staged_sockets().len(),s.end_socket_call(Ok(())).is_err());
        s.note_socket_overload("remote".into());
        bytes(format!("seam_store_socket_note(why: {},edit dst: buf.as_mut_slice())",lit("remote")),s.socket_overload().unwrap().as_bytes());
        assert!(s.end_socket_call(Ok(1)).is_err());
        assert_eq!(s.socket_call(),SocketCall::None);
        let staged=s.take_sockets();
        for (r,op) in &staged[..2]{
            let (tag,b)=match op{SocketOp::Text(s)=>(0,s.as_bytes()),SocketOp::Binary(b)=>(1,b.as_slice()),_=>unreachable!()};
            println!("seam_test_socket_payload(r: {r},kind: {tag},code: 0,b: {})",lit(b));
        }
        s.set_socket_call(call);
        sock.close(&mut s,4999,"雪").unwrap();
        let why=sock.send_text(&mut s,"x").unwrap_err().to_string();
        assert!(why.contains("not open"));
        let (r,SocketOp::Close{code,reason})=&s.staged_sockets()[0] else{unreachable!()};
        println!("seam_test_socket_payload(r: {r},kind: 2,code: {code},b: {})",lit(reason));
    }
    for mode in 0..3 {
        for (kind, code, n, buf, ticket) in [
            (0, 0, 4, 0, 9),
            (1, 0, 4, 0, 8),
            (2, 1000, 123, 0, 9),
            (2, 3000, 124, 0, 9),
            (2, 1001, 0, 0, 9),
            (2, 2999, 0, 0, 9),
            (2, 3000, 0, 0, 9),
            (2, 4999, 0, 0, 9),
            (2, 5000, 0, 0, 9),
            (3, 0, 0, 0, 9),
            (1, 0, 1048576, 0, 9),
            (0, 0, 4, 1048572, 9),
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
    for message in ["","old 🦌","a\0b"] {
        let owner = ModuleIdentity::default();
        let initial = owner.instance();
        let second = initial.clone();
        let same = initial == second;
        let held = initial.strong_count();
        owner.retire(message.into());
        let current = owner.instance();
        let different = initial == current;
        let loan = initial.failure().unwrap();
        let third = second.clone();
        drop(second);
        owner.retire("next".into());
        let rest = initial.strong_count();
        drop(third);
        println!("seam_test_generation(message: {},published: {},held: {held},rest: {rest},same: {same},different: {different})",lit(message),lit(loan));
    }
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

pub fn access() {
    let spec = "secret.keep allowed";
    let mut store = Store::new(spec, []);
    for (name, value) in [
        ("allowed", "ok"),
        ("ungranted", "secret"),
        ("exact.kept.x", "forbidden"),
    ] {
        let status = store.set(name, value);
        println!(
            "seam_test_write_access(name: {},ok: {})",
            lit(name),
            status.is_ok()
        );
        let n = store.reads();
        let got = store.read(name);
        let code = if n == store.reads() {
            0
        } else if got.is_err() {
            2
        } else if got.unwrap().is_none() {
            1
        } else {
            3
        };
        println!(
            "seam_test_read_access(name: {},value: {},occ: 0,present: {},code: {code})",
            lit(name),
            lit(value),
            status.is_ok()
        );
    }
    for (v, spec) in [
        (b"\xff".as_slice(), spec),
        (
            b"plaintext-leak".as_slice(),
            "secret.keep allowed user-presence",
        ),
    ] {
        let store = Store::new(spec, [("allowed".into(), v.to_vec())]);
        let code = match store.read("allowed") {
            Ok(None) => 1,
            Err(StoreError::Locked(_)) => 2,
            _ => panic!(),
        };
        let occ = store.occupancy("allowed").map_or(0, |o| o as u32 + 1);
        println!("seam_test_read_access(name: b\"allowed\",value: {},occ: {occ},present: true,code: {code})",lit(v));
    }
    let q = Request::get("https://example.test");
    let mut cases = vec![q.clone(), q.clone().prefetch()];
    for mode in [
        "default",
        "no-store",
        "reload",
        "no-cache",
        "force-cache",
        "only-if-cached",
    ] {
        cases.push(q.clone().cache(CacheMode::parse(Some(mode)).unwrap()));
    }
    for name in ["feed", "a", "feed-2", "a-"] {
        cases.push(q.clone().preload(name).unwrap())
    }
    for (i, a) in cases.iter().enumerate() {
        for b in [&q, &cases[(i + 1) % cases.len()], a] {
            println!("seam_request_http_equal(cache: {},other: {},prefetch: {},prefetched: {},name: {},preload: {})=={}",a.cache as u32,b.cache as u32,a.prefetch,b.prefetch,lit(a.preload.as_deref().unwrap_or("")),lit(b.preload.as_deref().unwrap_or("")),a==b);
        }
    }
}

pub fn dispatch() {
    let native = Native::default();
    native.host_call(Some(Arc::new(|_| Ok(b"host".to_vec()))));
    let f = native.hosted_call().unwrap();
    let named = r#"{"extension":"mod","sync":"get","owner":"abc"}"#;
    for installed in [false, true] {
        if installed {
            native.sync(
                [
                    ("mod.get#abc".into(), Some(b"cache".to_vec())),
                    ("mod.set".into(), None),
                ]
                .into_iter()
                .collect(),
            )
        }
        for raw in [
            named,
            r#"{"extension":"mod","sync":"set"}"#,
            r#"{"extension":"mod","sync":"get"}"#,
            "{}",
            "bad",
            r#"{"extension":"mod","sync":"get","\u006fwner":"abc"}"#,
        ] {
            let result = f(raw.as_bytes()).unwrap();
            let action = match result.as_slice() {
                b"host" => 1,
                b"cache" => 3,
                br#"{"error":"NotSupportedError"}"# => 2,
                _ => panic!(),
            };
            println!(
                "seam_test_native(raw: {},installed: {installed},action: {action})",
                lit(raw)
            )
        }
    }
    let own: NativeHandler = Arc::new(|_, _| {});
    let host: NativeHandler = Arc::new(|_, _| {});
    for a in [false, true] {
        for b in [false, true] {
            native.set(a.then(|| own.clone()));
            native.host(b.then(|| host.clone()));
            let id = native
                .handler()
                .map_or(0, |f| if Arc::ptr_eq(&f, &own) { 1 } else { 2 });
            println!(
                "seam_source_native_handler(own: {},hosted: {})=={id}",
                a as u32,
                b as u32 * 2
            )
        }
    }
    for msg in ["", "hi", "é\n"] {
        let v = failure::Failure::error(msg.into());
        println!(
            "seam_test_failure(message: {},code: {},n: {},reason: {})",
            lit(msg),
            v.code as u32 + 1,
            v.message.len(),
            v.reason.len()
        )
    }
}

pub fn defaults() {
    struct Lease;
    impl SecretLease for Lease {
        fn read(&self) -> Result<Option<String>,String> { panic!("default read") }
        fn write(&self,_:Option<&str>) -> Result<(),String> { panic!("default write") }
    }
    println!("seam_secrets_default(9)=={}",Lease.begin_effect().is_ok());
    println!("seam_secrets_default(10)=={}",Lease.finish().is_ok());
}
