use super::*;
use wire::*;

fn code(words: &[&str], value: Option<&str>) -> usize {
    words
        .iter()
        .position(|&s| s == value.unwrap_or_default())
        .unwrap_or_else(|| panic!("{value:?}"))
}

fn check(q: Request) {
    let f = flags(&q);
    let url = lit(&q.url);
    let method = lit(&q.method);
    let args = format!("f: {f},method: {method},url: {url}");
    let bits = [
        q.is_ordered(),
        q.is_plain_http(),
        q.has_effects(),
        q.is_held(),
        q.is_native(),
        q.is_auth(),
        q.is_process(),
    ];
    let expected = bits
        .iter()
        .enumerate()
        .fold(0usize, |a, (i, b)| a | ((*b as usize) << i));
    println!("seam_request_class({args})=={expected}");
    if q.prefetch {
        println!("seam_request_http_set_prefetch({})=={f}", f & !8192);
        println!(
            "seam_request_http_prefetch({args})=={}",
            q.prefetch_refusal().is_some()
        );
    }
    if q.idle_timeout_ms.is_some() || q.timeout_ms.is_some() {
        println!(
            "seam_request_timeout(f: {f},url: {url},idle: {},ms: {})=={}",
            q.idle_timeout_ms.unwrap_or(0),
            q.timeout_ms.unwrap_or(0),
            code(TIME, q.timeout_refusal())
        );
    }
    for (path, writing, result) in [
        (&q.body_from, false, code(FROM, q.body_from_refusal())),
        (&q.body_to, true, code(TO, q.body_to_refusal())),
    ] {
        if let Some(path) = path {
            println!(
                "seam_request_body({args},path: {},writing: {writing})=={result}",
                lit(path)
            );
        }
    }
    if let HttpScheduling::Independent { max_response_bytes } = q.http {
        println!(
            "seam_request_ceiling(f: {f},limit: {max_response_bytes})=={}",
            code(LIMIT, q.ceiling_refusal())
        );
    }
    if q.upload_progress {
        let tag=code(UP,q.upload_progress_refusal());
        bytes(format!("seam_upload_reason(status: {tag},edit dst: buf.as_mut_slice())"),q.upload_progress_refusal().unwrap_or("").as_bytes());
        println!("seam_upload_enable({})=={f}", f & !128);
        println!(
            "seam_upload_refusal({args},redirect: {})=={}",
            q.redirect as u32,
            code(UP, q.upload_progress_refusal())
        );
    }
    if let Some(p) = &q.long_poll {
        println!(
            "seam_request_long_poll({args},cursor: {},field: {})=={}",
            lit(&p.cursor),
            lit(&p.from),
            code(POLL, q.long_poll_refusal())
        );
    }
}
fn stream(q: Request) -> Request {
    let Answer::Later(q) = Answer::stream(q) else {
        panic!()
    };
    q
}
pub fn harvest() {
    for (url,data,token) in [("","",0),("https://e.test/雪","a\0b",u64::MAX)]{
        let b=data.as_bytes();
        for (tag,q) in [
            Request::get(url),Request::native(b.to_vec()),Request::auth(b.to_vec()),
            Request::socket(url),Request::post_json(url,data),Request::storage(b.to_vec()),
            Request::capture_surface(url),Request::restore_surface(url,b.to_vec()),
            Request::listen(url,Default::default()),Request::continuation(token)
        ].into_iter().enumerate(){
            let mut payload=q.storage.as_deref().unwrap_or(&q.body);
            let (surface,name)=match q.surface.as_deref(){
                Some(SurfaceRequest::Capture{name})=>(1,name.as_str()),
                Some(SurfaceRequest::Restore{name,bytes})=>{payload=bytes;(2,name.as_str())},
                None=>(0,""),
                _=>unreachable!()
            };
            let (key,value)=q.headers.first().cloned().unwrap_or_default();
            let limit=match q.http{HttpScheduling::Ordered=>0,HttpScheduling::Independent{max_response_bytes}=>max_response_bytes};
            println!("seam_test_new(tag: {tag},url: {},data: {},token: {token},method: {},target: {},k: {},v: {},name: {},payload: {},flags: {},limit: {limit},surface: {surface},continuation: {})",lit(url),lit(b),lit(&q.method),lit(&q.url),lit(key),lit(value),lit(name),lit(payload),flags(&q),q.continuation.unwrap_or_default());
        }
    }
    for name in [
        "default",
        "no-store",
        "reload",
        "no-cache",
        "force-cache",
        "only-if-cached",
        "other",
        "",
    ] {
        let id = CacheMode::parse(Some(name))
            .map(|x| x as u32)
            .unwrap_or(u32::MAX);
        println!("seam_request_http_cache_parse({})=={id}", lit(name));
    }
    for name in ["follow", "manual", "error", "invalid"] {
        let id = Redirect::parse(Some(name))
            .map(|x| x as u32)
            .unwrap_or(u32::MAX);
        println!("seam_request_http_redirect_parse({})=={id}", lit(name));
    }
    let base = "https://example.test";
    let get = || Request::get("https://example.test/data");
    for name in ["a","z","a0","a9","a-","a/","a:","a@","a{","-","_","0","a_", "aZ", "aé"] {
        let result=get().preload(name);
        println!("seam_request_http_preload({})=={}",lit(name),result.is_ok());
        if let Err(e)=result {
            bytes("seam_request_http_reason(preload: true,edit dst: buf.as_mut_slice())".into(),e.as_bytes());
        }
    }
    let why = get().body_from("app:/a").prefetch().prefetch_refusal().unwrap();
    bytes("seam_request_http_reason(preload: false,edit dst: buf.as_mut_slice())".into(),why.as_bytes());
    for method in [
        "GET", "HEAD", "POST", "PUT", "PATCH", "DELETE", "OPTIONS", "TRACE",
    ] {
        check(Request {
            method: method.into(),
            ..get()
        });
    }
    for q in [
        get().body_to("app:/cache/reply"),
        Request::post_json(&get().url, "").body_from("app:/data/body"),
        Request {
            stream: true,
            ..get()
        },
        Request::storage(b"{}".to_vec()),
        Request::continuation(1),
        Request::capture_surface("canvas"),
        Request {
            socket: true,
            ..get()
        },
        Request {
            listen: Some(Box::default()),
            ..get()
        },
        get().long_poll("cursor", "id"),
        get().upload_progress(),
        Request::native(vec![]),
        get().independent_http(4096),
        Request::get(PROCESS_URL),
        Request::get(auth::AUTH_URL),
        Request::get(base).prefetch(),
        Request::get(base).body_to("app:/data/a").prefetch(),
        Request::post_json(base, "")
            .body_from("app:/data/a")
            .prefetch(),
        Request::get(base).independent_http(1024).prefetch(),
    ] {
        check(q)
    }
    let x = "https://example.test/x";
    let limit = "é".repeat(256);
    let over = "é".repeat(257);
    for (cursor,field) in [("c","f"), ("",""), ("c",""), (&limit[..],&limit[..]),
        (&over[..],""), ("c",&over[..]), ("x",".id"), ("x","a."), ("x","a.b"), ("x","a.b.c")] {
        check(stream(Request::get(x)).long_poll(cursor,field));
    }
    check(Request::native(vec![]).long_poll("",""));
    check(stream(Request::get("ws://a")).long_poll("",""));
    check(stream(Request::get(x).body_from("app:/tmp/z")).long_poll("",""));
    check(stream(Request::get(x).body_to("app:/tmp/z")).long_poll("",""));
    let post = || Request::post_json(x, "{}");
    check(post());
    check(Request {
        method: "delete".into(),
        url: "HTTP://example.test/x".into(),
        ..post()
    });
    for m in ["GET", "HEAD", "OPTIONS", "TRACE"] {
        check(Request {
            method: m.into(),
            ..post()
        })
    }
    for url in [auth::AUTH_URL, NATIVE_URL] {
        check(Request {
            url: url.into(),
            ..post()
        })
    }
    for q in [
        Request {
            stream: true,
            ..post()
        },
        post().held(),
        Request {
            continuation: Some(1),
            ..post()
        },
        Request {
            socket: true,
            ..post()
        },
        Request {
            storage: Some(vec![]),
            ..post()
        },
        Request {
            surface: Request::capture_surface("x").surface,
            ..post()
        },
        Request::continuation(7),
        Request::get(x).body_to("app:/data/b").held(),
    ] {
        check(q)
    }
    let p = Request::post_json(x, "");
    for q in [
        p.clone().body_from("app:/data/a"),
        p.clone().body_to("app:/data/b"),
        p.body_from("app:/data/a").body_to("app:/data/b"),
    ] {
        check(q.clone());
        check(q.held());
    }
    let url = "https://x.test";
    let p = || Request::post_json(url, "").body_from("app:/tmp/a.jpg");
    check(p());
    for path in [
        "/tmp/a.jpg",
        "app:/tmp/../../etc/passwd",
        "app:/tmp/./a",
        "app:/tmp/a\0b",
    ] {
        check(Request::post_json(url, "").body_from(path))
    }
    for method in ["GET", "head"] {
        check(Request {
            method: method.into(),
            ..p()
        })
    }
    check(Request {
        body: b"x".to_vec(),
        ..p()
    });
    check(Request {
        url: "WSS://x.test/feed".into(),
        ..stream(p())
    });
    check(Request::native(vec![]).body_from("app:/tmp/a.jpg"));
    check(Request {
        method: "POST".into(),
        ..Request::storage(vec![]).body_from("app:/tmp/a.jpg")
    });
    let g = || Request::get(url).body_to("app:/cache/a");
    for path in [
        "app:/cache/a.jpg",
        "/cache/a.jpg",
        "app:/cache/../a",
        "app:/cache/./a",
        "app:/cache/a\0",
        &format!("app:/cache/{}", "a".repeat(4096)),
    ] {
        check(Request::get(url).body_to(path))
    }
    for q in [
        Request::post_json(url, "{}").body_to("app:/cache/a.jpg"),
        Request::post_json(url, "")
            .body_to("app:/cache/a.jpg")
            .body_from("app:/tmp/b"),
        Request {
            method: "HEAD".into(),
            ..g()
        },
        stream(g()),
        Request::native(vec![]).body_to("app:/cache/a"),
        g().independent_http(MAX_BODY_TO_BYTES),
        g().independent_http(MAX_BODY_TO_BYTES + 1),
        Request::get(url).independent_http((64 << 20) + 1),
    ] {
        check(q)
    }
    for n in [0, 1, 1000, MAX_TIMEOUT_MS, MAX_TIMEOUT_MS + 1] {
        check(Request::get(base).timeout(n))
    }
    for n in [0, 1, MAX_TIMEOUT_MS, MAX_TIMEOUT_MS + 1] {
        check(stream(Request::get("wss://x.test/")).idle_timeout(n).timeout(0));
        check(Request::native(vec![]).idle_timeout(n).timeout(n));
    }
    check(Request::native(vec![]).timeout(1));
    check(stream(Request::native(vec![])).timeout(1));
    check(Request::storage(vec![]).timeout(0));
    for n in [0, 1, 64 << 20, (64 << 20) + 1, MAX_BODY_TO_BYTES, MAX_BODY_TO_BYTES + 1] {
        check(Request::get(url).independent_http(n));
        check(g().independent_http(n));
    }
    for n in [4096, 4097] {
        let path = format!("app:/tmp/{}", "a".repeat(n - 9));
        check(Request::post_json(url,"").body_from(&path));
        check(Request::get(url).body_to(&path));
    }
    check(stream(Request::native(vec![]).body_to("app:/tmp/..")));
    check(stream(Request::get("wss://x.test")).body_from("app:/tmp/x"));
    check(Request { method:"HEAD".into(), ..stream(g()) });
    for limit in [None, Some(4096), Some(0)] {
        let q = Request::get("https://example.test/e");
        let q = if let Some(n) = limit {
            q.independent_http(n)
        } else {
            q
        };
        let HttpScheduling::Independent { max_response_bytes } = stream(q.clone()).http else {
            panic!()
        };
        println!(
            "seam_request_stream(f: {},limit: {})=={max_response_bytes}",
            flags(&q),
            limit.unwrap_or(0)
        );
    }
    let up = |url| {
        stream(Request {
            method: "POST".into(),
            ..Request::get(url).upload_progress()
        })
    };
    let u = "https://example.test/up";
    for address in ["WS:x", "http:x", "HtTpS://x", "1a:x", "t+7.x-y:", "ws!", "local", ":", ""] {
        check(up(address));
    }
    let none = Request::get(u);
    println!("seam_upload_refusal(f: {},method: {},url: {},redirect: 0)=={}",flags(&none),lit(&none.method),lit(u),code(UP,none.upload_progress_refusal()));
    let sample=Message::upload_progress(0, 1);
    for data in ["", "{}",r#"{"loaded":1}"#,r#"{"total":2}"#,r#"{"loaded":1,"total":}"#,r#"{"loaded":-1,"total":2}"#,r#"{"loaded":2,"total":18446744073709551616}"#,r#"{"total":6,"loaded":00042x}"#] {
        let v=Message{data:data.into(),..sample.clone()};
        let ans=v.sent();
        let (a,b)=ans.unwrap_or_default();
        println!("seam_test_sent(event: {},id: {},data: {},present: {},a: {a},b: {b})",lit(&v.event),lit(&v.id),lit(data),ans.is_some());
    }
    for url in [
        u,
        "exact-native:",
        "ftp://example.test/up",
        "app:/data/up",
        "/up",
        "wss://example.test/up",
    ] {
        check(up(url))
    }
    for q in [
        Request::get("https://example.test/").upload_progress(),
        Request {
            method: "get".into(),
            ..up(u)
        },
        up(u).long_poll("since", "seq"),
        Request {
            redirect: Redirect::Manual,
            ..up(u)
        },
        up(u).timeout(300000),
        Request {
            upload_progress: false,
            ..up(u).timeout(300000)
        },
        Request::get("wss://example.test/feed").idle_timeout(60000),
        up(u).idle_timeout(60000),
    ] {
        check(q)
    }
    for url in [
        "wss://example.test/feed",
        "WS://example.test/feed",
        "https://example.test/events",
    ] {
        for idle in [60000, 0, 3600001] {
            check(stream(Request::get(url)).idle_timeout(idle))
        }
    }
    for (a, b) in [(65536, 4194304), (0, 0), (u64::MAX, u64::MAX)] {
        let m = Message::upload_progress(a, b);
        for (start, msg) in [(true, Message::upload_start()), (false, m.clone())] {
            println!("seam_test_upload(start: {start},loaded: {a},total: {b},event: {},id: {},data: {})",
                lit(&msg.event),lit(&msg.id),lit(&msg.data));
            println!("seam_upload_started(event: {},id: {})=={}",lit(&msg.event),lit(&msg.id),msg.upload_started());
        }
        bytes(
            format!("seam_upload_progress(loaded: {a},total: {b},edit dst: buf.as_mut_slice())"),
            m.data.as_bytes(),
        );
        for v in [
            m.clone(),
            Message {
                event: "progress".into(),
                ..m.clone()
            },
            Message {
                id: "7".into(),
                ..m.clone()
            },
        ] {
            let (x, y) = v.sent().unwrap_or_default();
            println!(
                "seam_test_sent(event: {},id: {},data: {},present: {},a: {x},b: {y})",
                lit(&v.event),
                lit(&v.id),
                lit(&v.data),
                m.id == v.id && m.event == v.event
            );
        }
    }
    for name in [
        "chat",
        "",
        "chat v2",
        "a\0b\t\u{301}\u{1f}",
        "🤐\\\"",
        "chat/v2",
        "é",
        "a=b",
        "a,b",
        "a\r\nb",
        "!#$%&'*+-.^_\u{60}|~",
    ] {
        for url in [base, "wss://example.test"] {
            let q = Request::get(url).protocols([name]);
            let status = if q.is_ok() {
                0
            } else if q.as_ref().unwrap_err().starts_with("invalid") {
                2
            } else {
                1
            };
            if let Err(e) = q {
                bytes(format!("seam_request_socket_error(status: {status},name: {},edit dst: buf.as_mut_slice())",lit(name)),e.as_bytes());
            }
            println!(
                "seam_test_protocol(url: {},s: {},a: {},b: 0,c: 0,count: 1)=={status}",
                lit(url),
                lit(name),
                name.len()
            );
        }
    }
    for url in ["ws:", "WS:", "Wss:test", "w:", "wsss:", "https:", "", "ws"] {
        println!("seam_request_socket_url({})=={}",lit(url),Request::get(url).protocols(["token"]).is_ok());
    }
    let empty=Request::get(base).protocols(Vec::<String>::new());
    println!("seam_test_protocol(url: {},s: {},a: 0,b: 0,c: 0,count: 0)=={}",lit(base),lit(""),u32::from(empty.is_err()));
    for names in [
        vec!["a","b","a"],
        vec!["a","bb","bb"],
        vec!["a","b","c"],
        vec![],
        vec!["chat", "chat"],
        vec!["chat.v2", "Chat.v2", "!#$%&'*+-.^_\u{60}|~"],
    ] {
        let url = "wss://example.test";
        let mut ends = [0; 3];
        let mut s = String::new();
        for (i, n) in names.iter().enumerate() {
            s.push_str(n);
            ends[i] = s.len()
        }
        let status = if Request::get(url).protocols(names.clone()).is_ok() {
            0
        } else {
            let e = Request::get(url).protocols(names.clone()).unwrap_err();
            let i = names.len()-1;
            bytes(format!("seam_request_socket_error(status: 3,name: {},edit dst: buf.as_mut_slice())",lit(names[i])),e.as_bytes());
            ((i as u64) << 32) | 3
        };
        println!(
            "seam_test_protocol(url: {},s: {},a: {},b: {},c: {},count: {})=={status}",
            lit(url),
            lit(s),
            ends[0],
            ends[1],
            ends[2],
            names.len()
        );
    }
    for url in [base, "wss://example.test"] {
        for stream in [false, true] {
            for protocols in [vec![], vec!["chat".to_string()]] {
                let q = Request {
                    stream,
                    protocols,
                    ..Request::get(url)
                };
                println!(
                    "seam_request_socket_refusal(f: {},url: {},count: {})=={}",
                    flags(&q),
                    lit(url),
                    q.protocols.len(),
                    q.protocols_refusal().is_some()
                );
            }
        }
    }
}

pub fn vocab() {
    use failure::{Failure, FailureCode};
    use presence::Occupancy;
    for o in [
        Occupancy::Absent,
        Occupancy::Plain,
        Occupancy::Pending,
        Occupancy::Locked,
    ] {
        let id = o as u32 + 1;
        println!("seam_presence_locked({id})=={}", o.locked());
        println!("seam_presence_parse({})=={id}", lit(o.word()));
        bytes(
            format!("seam_presence_name(id: {id},edit dst: buf.as_mut_slice())"),
            o.word().as_bytes(),
        );
    }
    for c in FailureCode::ALL {
        let id = c as u32 + 1;
        println!("seam_failure_parse({})=={id}", lit(c.name()));
        bytes(
            format!("seam_failure_name(id: {id},edit dst: buf.as_mut_slice())"),
            c.name().as_bytes(),
        );
        for reason in ["", "E_RULE"] {
            let f = Failure {
                code: c,
                message: "m".into(),
                reason: reason.into(),
            };
            bytes(
                format!(
                    "seam_failure_exposed_code(id: {id},reason: {},edit dst: buf.as_mut_slice())",
                    lit(reason)
                ),
                f.exposed_code().as_bytes(),
            );
        }
    }
    for kind in [
        FailureKind::Network,
        FailureKind::Refused,
        FailureKind::Unsupported,
        FailureKind::Aborted,
        FailureKind::Timeout,
        FailureKind::NotFound,
    ] {
        println!(
            "seam_failure_of_kind({})=={}",
            kind as u32,
            FailureCode::of_kind(kind) as u32 + 1
        );
    }
    for name in ["", "timeout", "error", "UNKNOWN"] {
        for reason in ["", "abc"] {
            let code = match FailureCode::seam_error(Some(name), "x".into(), Some(reason)) {
                DataError::Unavailable(_) => 0,
                DataError::Failed(c, ..) => c as u32 + 1,
                _ => panic!(),
            };
            println!(
                "seam_failure_seam_error(name: {},reason: {})=={code}",
                lit(name),
                lit(reason)
            );
        }
    }
    for name in [
        None,
        Some("default"),
        Some("no-cache"),
        Some("reload"),
        Some("no-store"),
        Some("force-cache"),
        Some("only-if-cached"),
        Some("manual"),
        Some("follow"),
        Some("error"),
        Some("other"),
    ] {
        for cache in [false, true] {
            let result = if cache {
                CacheMode::parse(name).map(|v| (v as u32, v.name()))
            } else {
                Redirect::parse(name).map(|v| (v as u32, v.name()))
            };
            let s = lit(name.unwrap_or(""));
            let id = result.as_ref().map(|v| v.0).unwrap_or(u32::MAX);
            println!(
                "seam_request_http_mode(cache: {cache},present: {},s: {s})=={id}",
                name.is_some()
            );
            match result {
                Ok((_,word))=>{
                    let family=if cache {"cache"}else{"redirect"};
                    bytes(format!("seam_request_http_{family}_name(id: {id},edit dst: buf.as_mut_slice())"),word.as_bytes())
                }
                Err(e)=>bytes(format!("seam_request_http_error(cache: {cache},s: {s},edit dst: buf.as_mut_slice())"),e.as_bytes())
            }
        }
    }
}

pub fn process_work() {
    for op in [ProcessOp::Write{data:vec![0;11],drain:true},ProcessOp::End,ProcessOp::Kill("SIGTERM".into())] {
        let (tag,n)=match &op { ProcessOp::Write{data,..}=>(0,data.len()),ProcessOp::End=>(1,0),ProcessOp::Kill(s)=>(2,s.len()) };
        println!("seam_process_size(op: {tag},bytes: {n})=={}",op.size());
        for (declared,name) in [(false,op.name()),(true,op.declared())] {
            bytes(format!("seam_process_op_name(op: {tag},declared: {declared},edit dst: buf.as_mut_slice())"),name.as_bytes());
        }
    }
    for name in ["spawn","execFile","execPath","loginEnv","appEnv","Spawn",""] {
        let call=format!("seam_process_declared_name(s: {},edit dst: buf.as_mut_slice())",lit(name));
        if let Some(decl)=process::declared_name(name) {
            bytes(call,decl.as_bytes());
            let id=process::KINDS.iter().position(|p| p.0==name).unwrap()+1;
            bytes(format!("seam_process_kind_name(id: {id},edit dst: buf.as_mut_slice())"),name.as_bytes());
        } else {
            println!("{call}==SEAM_NONE");
        }
    }
    for body in [br#"{"kind":"spawn","program":"path:ssh"}"#.as_slice(),br#"{"kind":"execPath"}"#,b"",b"\x00\xff"] {
        for (stream,limit) in [(true,1<<20),(false,4096),(false,0),(true,u32::MAX)] {
            let q=Request::process(body.to_vec(),stream,limit);
            let HttpScheduling::Independent{max_response_bytes}=q.http else { panic!() };
            println!("seam_test_process(body: {},stream: {stream},limit: {limit},flags: {},bound: {max_response_bytes},method: {},url: {},want: {})",lit(body),flags(&q),lit(&q.method),lit(&q.url),lit(&q.body));
            check(q);
        }
    }
}
