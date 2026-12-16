use exact_session_api::*;
use std::io::{Cursor, ErrorKind};
fn main() {
    fifth_audit();
    second_audit();
    let deep = format!("{}0{}", "[".repeat(500), "]".repeat(500));
    wire::<OpenVerdict>(
        119,
        41,
        &format!(r#"{{"text":"a","result":0,"findings":[],"extra":{deep}}}"#),
    );
    wire::<OpenVerdict>(
        120,
        41,
        &format!(r#"{{"text":"a","\u0072esult":{deep},"findings":[]}}"#),
    );
    wire::<OpenVerdict>(
        121,
        41,
        &format!(r#"{{"text":"a","result":0,"findings":[],"extra":[{deep},]}}"#),
    );
    wire::<Request>(
        122,
        10,
        &format!(r#"{{"ignored":{deep},"seq":1,"op":"url"}}"#),
    );
    wire::<Request>(123, 10, r#"{"seq":1,"op":"url","x":"\ud800"}"#);
    audit_cases();
    more();
    records();
    constructor();
    let limit = 16 * 1024 * 1024;
    for (i, n) in [limit + 1, limit, limit - 1, 5, 6].into_iter().enumerate() {
        let mut bytes = vec![b' '; n - 5];
        bytes.extend_from_slice(b"true\nfalse\n");
        let mut c = Cursor::new(bytes);
        let count = match receive::<bool>(&mut c) {
            Err(e) => {
                assert_eq!(e.kind(), ErrorKind::InvalidData);
                assert!(e.to_string().contains("reply exceeds"));
                assert_eq!(c.position(), 0);
                -1
            }
            Ok(Some(true)) => {
                let read = c.position();
                assert_eq!(receive::<bool>(&mut c).unwrap(), Some(false));
                assert_eq!(receive::<bool>(&mut c).unwrap(), None);
                read as i64
            }
            _ => panic!(),
        };
        println!(
            "pub fn test_frame{i}() -> bool:\n\tlet n=sa_next(held: {}, chunk: b\"true\\x0afalse\\x0a\")\n\tif n!={}: return false\n\tlet expected: i64={count}\n\tif n<0: return expected == -1\n\treturn n+{}==expected\n",
            n - 5,
            count.min(5),
            n - 5
        );
    }
}
fn lit(b: impl AsRef<[u8]>) -> String {
    let mut s = String::from("b\"");
    for &c in b.as_ref() {
        if c >= 32 && c < 127 && c != 34 && c != 92 {
            s.push(c as char)
        } else {
            s.push_str(&format!("\\x{c:02x}"))
        }
    }
    s.push('"');
    s
}
fn display(i: usize, k: u32, v: &impl Both) {
    let json = lit(serde_json::to_vec(v).unwrap());
    let expected = v.to_string();
    println!(
        "pub fn test_display{i}() -> bool:\n\tvar buf: FixedArray[u8, 2048]=fixed_new()\n\tlet n=sa_display(kind: {k}, s: {json}, edit dst: buf.as_mut_slice())\n\treturn n=={} and buf.as_slice().eq_at(0, {})\n",
        expected.len(),
        lit(expected)
    );
}
trait Both: std::fmt::Display + serde::Serialize {}
impl<T: std::fmt::Display + serde::Serialize> Both for T {}
fn more() {
    display(80,6,&serde_json::from_str::<Why>(r#"{"build":{"target":"web","key":"a","previous_key":null,"steps":[{"name":"plan","status":"rebuilt","inputs":[{"file":"hello","range":[1,2,3,4]}],"elapsed_ms":20}]}}"#).unwrap());
    display(81,6,&serde_json::from_str::<Why>(r#"{"build":{"target":"ios","key":"k","previous_key":"old","steps":[{"name":"link","status":"reused","inputs":[],"reason":"warm"}],"publication":{"selection":{"device":"iPad","mode":"debug"},"cache_key":"abc","executable_bytes":18446744073709551615,"bundle_bytes":4,"open_reused":true,"reinstalled":true,"plan_replaced_in_place":{"file":"p","range":null},"live_plan_revision":7}}}"#).unwrap());
    display(82,6,&serde_json::from_str::<Why>(r#"{"build":{"target":"ios","key":"k","previous_key":null,"steps":[{"name":"link","status":"rebuilt","inputs":[]}],"publication":{"selection":{},"cache_key":"x","executable_bytes":0,"bundle_bytes":2,"open_reused":false}}}"#).unwrap());
    display(83,6,&serde_json::from_str::<Why>(r#"{"node":{"subject":"nod","node":0,"mount":{"site":18446744073709551615,"keys":["","a,\"b","ß"]},"declared":null,"mounted":null,"handler":null}}"#).unwrap());
    wire::<Stated>(
        65,
        76,
        r#"{"path":"p","written":[{"input":"back","turn":1,"checkpoint":"c"},{"new":"a","path":"p"}],"earlier":[]}"#,
    );
    wire::<Stated>(66, 76, r#"{"path":"p","written":[null,0],"earlier":[]}"#);
    wire::<Stated>(67, 76, r#"{"path":"p","written":[null],"earlier":[]}"#);
    wire::<Noded>(
        68,
        77,
        r#"{"node":42,"subject":"x","mount":{"keys":["x"],"site":10}}"#,
    );
    wire::<Noded>(
        69,
        77,
        r#"{"node":42,"subject":"x","mount":{"keys":[1],"site":10}}"#,
    );
    let mut seed = 0x5eed123456789abcu64;
    let mut input = vec![
        "",
        "+",
        ".",
        "3.",
        "0.0.0",
        "-1.0",
        "0001.+fe",
        "0.00000000000000001",
        "1.aBcD",
        "1.0x12",
        "1.G",
        "3.+",
        "18446744073709551616.1",
        "0.10000000000000000",
        "1. ",
        ".1",
        "0.-1",
        "+3.F",
    ]
    .into_iter()
    .map(str::to_string)
    .collect::<Vec<_>>();
    for i in 0..24 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let x = match i {
            0 => 0,
            1 => u64::MAX,
            _ => seed,
        };
        let y = match i {
            0 => 0,
            1 => u64::MAX,
            _ => seed.rotate_left(13),
        };
        let c = checkpoint(x, y);
        println!(
            "pub fn test_checkpoint{i}() -> bool:\n\tvar buf: FixedArray[u8, 37]=fixed_new()\n\tlet n=sa_checkpoint(turns: {x}, digest: {y}, edit dst: buf.as_mut_slice())\n\treturn n=={} and buf.as_slice().eq_at(0, {})\n",
            c.len(),
            lit(&c)
        );
        input.push(c);
    }
    for (i, s) in input.iter().enumerate() {
        let res = parse_checkpoint(s);
        let (a, b) = res.unwrap_or((0, 0));
        println!(
            "pub fn test_parse{i}() -> bool:\n\tvar pair: FixedArray[u64, 2]=fixed_new()\n\tlet ok=sa_parse(id: {}, edit pair: pair.as_mut_slice())\n\treturn ok=={} and pair[0]=={a} and pair[1]=={b}\n",
            lit(s),
            res.is_some()
        );
    }
    for (i, s) in [
        r#"{"open":{"url":"/"}}"#,
        r#"{"press":{"target":"t"}}"#,
        r#"{"type":{"target":"a","text":"\"ß\n😄"}}"#,
        r#""back""#,
        r#"{"scroll":{"target":"t","offset":null}}"#,
        r#"{"scroll":{"target":"t","offset":"1"}}"#,
        r#"{"clock":{"by_ms":null}}"#,
        r#"{"clock":{"by_ms":"10"}}"#,
        r#"{"deliver":{"ticket":2,"reply":"response 200"}}"#,
        r#"{"edit":{"token":"t"}}"#,
        r#"{"style":{"target":"t","property":"w","value":null}}"#,
        r#"{"style":{"target":"t","property":"w","value":"1"}}"#,
        r#"{"other":{"kind":"fixture"}}"#,
    ]
    .iter()
    .enumerate()
    {
        display(i, 0, &serde_json::from_str::<Input>(s).unwrap());
    }
    let h = Handler::Action {
        name: "edit".into(),
        at: None,
    };
    for (i, v) in [
        h.clone(),
        Handler::Lands {
            target: "id".into(),
            at: Some("a:1".into()),
        },
        Handler::Router,
        Handler::Absent,
    ]
    .iter()
    .enumerate()
    {
        display(20 + i, 1, v)
    }
    for (i, v) in [
        Commit::Accepted,
        Commit::Refused { cause: "x".into() },
        Commit::ReplyRefused {
            cause: "bad".into(),
        },
        Commit::Door {
            verdict: "stale".into(),
        },
    ]
    .iter()
    .enumerate()
    {
        display(30 + i, 3, v)
    }
    let w = Written {
        path: "a".into(),
        old: None,
        new: "on".into(),
        at: Some("line".into()),
    };
    display(40, 2, &w);
    let mount = Mount {
        site: 13,
        keys: vec!["x".into(), "y".into()],
        use_id: Some(4),
    };
    let mut turn = Recorded {
        turn: 2,
        checkpoint: "at".into(),
        input: Input::Back,
        arrival: Some(1.0.try_into().unwrap()),
        handler: h.clone(),
        writes: vec![w.clone()],
        issued: vec![Issued {
            ticket: 12,
            method: "GET".into(),
            url: "/a".into(),
            target: "q".into(),
        }],
        cancelled: vec![2, 3],
        completed: Some(4),
        commit: Commit::Accepted,
        url: "/".into(),
        revisions: Revisions::default(),
        mounted: vec![mount.clone(), mount.clone()],
        unmounted: vec![mount.clone()],
    };
    display(41, 4, &turn);
    wire::<Answer>(85, 37, r#"{"style_set":{"Ok":["x"]}}"#);
    wire::<Answer>(
        86,
        37,
        r#"{"style_set":{"Err":{"message":"no","target":false}}}"#,
    );
    wire::<Input>(
        87,
        55,
        r#"{"studio":{"tick":{"wait_ms":18446744073709551615}}}"#,
    );
    wire::<Input>(
        88,
        55,
        r#"{"studio":{"declare":[{"host":"web","name":"s","url":"u","prefix":[],"reads":[],"fixture":[],"cached":{"preview":{"url":"/","seen":[{"style":{"test_id":"a","value":"red","property":"fg"}}]},"design":"ok"}}]}}"#,
    );
    wire::<Request>(
        89,
        10,
        r#"{"seq":5,"op":{"studio":{"op":"read","bounds":{"live":8,"refreshes":2}}}}"#,
    );
    let sample = serde_json::to_string(&turn).unwrap();
    wire::<Recorded>(70, 54, &sample);
    wire::<Recorded>(
        71,
        54,
        &sample.replace("\"arrival\":1.0", "\"arrival\":-1.0"),
    );
    wire::<Recorded>(
        72,
        54,
        &sample.replace(
            "\"arrival\":1.0",
            r#""arrival":{"observed_ms":2,"ingress_ms":1}"#,
        ),
    );
    wire::<EditPlace>(73, 52, r#"{"was":"red","file":"a","start":0,"end":3}"#);
    wire::<EditPlace>(74, 52, r#"{"file":null,"was":"red","start":0,"end":3}"#);
    wire::<Input>(75, 55, r#"{"studio":"read"}"#);
    wire::<Input>(
        76,
        55,
        r#"{"studio":{"input":{"input":{"type":{"text":"y","test_id":"x"}},"scenario":"s"}}}"#,
    );
    wire::<Input>(77, 55, r#"{"studio":{"tick":{"wait_ms":-1}}}"#);
    let declaration = r#"{"studio":{"declare":[{"host":"web","name":"s","url":"u","prefix":["back"],"reads":[{"texts":"a"}],"fixture":[{"method":"g","url":"u","reply":{"response":{"status":65535,"body":"b"}}}]}]}}"#;
    wire::<Input>(78, 55, declaration);
    wire::<Input>(79, 55, &declaration.replace("65535", "65536"));
    let build = r#"{"build":{"target":"ios","steps":[{"status":"reused","name":"link","inputs":[{"file":"p","range":[1,2,3,4]}]}],"key":"k","publication":{"bundle_bytes":4,"executable_bytes":2,"cache_key":"c","selection":{"b":"v","a":"x"}}}}"#;
    wire::<Why>(80, 74, build);
    wire::<Why>(81, 74, &build.replace("[1,2,3,4]", "[1,2,3]"));
    wire::<Why>(82, 74, &build.replace(r#""v""#, "false"));
    wire::<Why>(83, 74, &build.replace("reused", "rebuild"));
    wire::<Why>(84, 74, &build.replace("1,2,3,4", "1,2,3,4294967296"));
    let by = Cited::of(&turn);
    display(42, 5, &by);
    println!(
        "pub fn test_cite() -> bool:\n\tvar buf: FixedArray[u8, 256]=fixed_new()\n\tlet n=sa_cite(s: {}, edit dst: buf.as_mut_slice())\n\treturn n=={} and buf.as_slice().eq_at(0, {})\n",
        lit(serde_json::to_vec(&turn).unwrap()),
        serde_json::to_vec(&by).unwrap().len(),
        lit(serde_json::to_vec(&by).unwrap())
    );
    turn.input = Input::Edit { token: "a".into() };
    display(43, 4, &turn);
    turn.input =
        serde_json::from_str::<Input>(r#"{"style":{"target":"x","property":"fg","value":null}}"#)
            .unwrap();
    display(44, 4, &turn);
    turn.input = serde_json::from_str::<Input>(r#"{"studio":"read"}"#).unwrap();
    display(45, 4, &turn);
    turn.input = Input::Back;
    turn.mounted.clear();
    turn.unmounted.clear();
    turn.arrival = serde_json::from_str(r#"{"ingress_ms":1.25,"observed_ms":2.5}"#).unwrap();
    display(46, 4, &turn);
    turn.completed = None;
    display(140, 4, &turn);
    turn.completed = Some(0);
    display(141, 4, &turn);
    turn.completed = Some(4);
    for i in 0..5 {
        let mut cite = by.clone();
        if i == 4 {
            cite.input = Input::Other {
                kind: "restore".into(),
            }
        }
        let how = match i {
            1 => How::Completed,
            3 => How::RefusedAtDoor,
            _ => How::Cancelled,
        };
        let settled = (i != 0).then_some(Settled {
            how,
            by: cite,
            because: "ok".into(),
        });
        display(
            50 + i,
            6,
            &Why::Request(Requested {
                ticket: 3,
                issued: by.clone(),
                handler: h.clone(),
                from: None,
                settled,
            }),
        );
    }
    for i in 0..2 {
        display(
            60 + i,
            6,
            &Why::ProvenanceExpired(ProvenanceExpired {
                ticket: 7,
                generation: (i == 0).then_some(1),
                uncertain: i == 1,
                cap_bytes: 99,
            }),
        );
    }
    let state = Stated {
        path: "value".into(),
        written: Some((by.clone(), w)),
        launched: None,
        earlier: vec![by.clone()],
        declared: None,
    };
    display(62, 6, &Why::State(state.clone()));
    let mut other = state.clone();
    other.written = None;
    display(63, 6, &Why::State(other.clone()));
    let mut excluded = Excluded {
        declared: None,
        use_id: Some(1),
        caller: None,
        kind: Some("list".into()),
        at: None,
        now: Some("empty".into()),
        reads: vec![state, other],
    };
    let mut decl = vec![excluded.clone()];
    excluded.kind = None;
    decl.push(excluded);
    display(
        64,
        6,
        &Why::Absent(Absent {
            subject: "id".into(),
            declarations: decl,
        }),
    );
    for i in 0..3 {
        let mut cite = by.clone();
        if i == 0 {
            cite.turn = 0;
        }
        display(
            70 + i,
            6,
            &Why::Node(Noded {
                subject: if i == 0 { "node 7" } else { "title" }.into(),
                node: 7,
                mount: mount.clone(),
                declared: None,
                mounted: (i != 2).then_some(cite),
                handler: Some(h.clone()),
                abandoned_request: Some("4".into()),
            }),
        );
    }
}
fn wire<T: serde::de::DeserializeOwned + serde::Serialize>(id: usize, k: u32, s: &str) {
    let source = lit(s);
    let expected = serde_json::from_str::<T>(s).map(|v| serde_json::to_vec(&v).unwrap());
    match &expected {
        Ok(expected) => {
            let item = receive::<T>(&mut Cursor::new(s)).unwrap().unwrap();
            let mut line = Vec::new();
            send(&mut line, &item).unwrap();
            assert_eq!(line.last(), Some(&10));
            assert_eq!(&line[..line.len() - 1], expected, "wire case {id}");
        }
        Err(_) => assert!(receive::<T>(&mut Cursor::new(s)).is_err(), "wire case {id}"),
    }
    let check = match expected {
        Ok(v) => format!("n=={} and buf.as_slice().eq_at(0, {})", v.len(), lit(v)),
        Err(_) => "n == -2".into(),
    };
    println!(
        "pub fn test_wire{id}() -> bool:\n\tvar buf: FixedArray[u8, 4096]=fixed_new()\n\tlet n=sa_wire(kind: {k}, s: {source}, edit dst: buf.as_mut_slice())\n\treturn {check}\n"
    )
}
fn records() {
    for (i, s) in [
        r#"{"op":"url","seq":1}"#,
        r#"{"seq":42,"op":{"type":{"text":"\u0061","test_id":"id"}}}"#,
        r#"{"seq":1,"op":{"wait":{"until":{"presented":null},"within_ms":7}}}"#,
        r#"{"seq":0,"op":{"start_verify":{}}}"#,
        r#"{"seq":1,"op":{"record":{"since":null}}}"#,
        r#"{"seq":7,"op":{"mounted":[1,2,3]}}"#,
        r#"{"seq":22,"op":{"start_verify":{"depth":4294967296}}}"#,
        r#"{"seq":22,"op": "screenn"}"#,
        r#"{"seq":-1,"op":"close"}"#,
        r#"{"seq":1,"seq":1,"op":"url"}"#,
        r#"{"seq":1}"#,
        r#"{"op":"url"}"#,
        r#"{"seq":1,"op":{"wait":{"until":{"settled":1},"within_ms":90000000,"host":"engine"}}}"#,
    ]
    .iter()
    .enumerate()
    {
        wire::<Request>(i, 10, s)
    }
    for (i,s) in [r#"{"unsaved":0,"refused":1,"unconfirmed":0,"within_ms":99}"#,r#"{"unsaved":0,"refused":1,"unconfirmed":0,"within_ms":99,"unstored_replies":0,"store_close":null}"#,r#"{"unsaved":0,"refused":1,"unconfirmed":0,"within_ms":99,"unstored_replies":2,"store_close":"no"}"#].iter().enumerate(){wire::<Ended>(20+i,49,s)}
    for (i, s) in [
        "closed",
        "out-of-order",
        "malformed",
        "unknown-checkpoint",
        "not-reproduced",
        "missed",
        "no-host",
        "busy",
        "edit-refused",
        "invalid",
    ]
    .iter()
    .enumerate()
    {
        wire::<Reply>(
            30 + i,
            35,
            &format!(
                r#"{{"checkpoint":"at","result":{{"Err":{{"message":"why","code":"{s}"}}}},"seq":1}}"#
            ),
        );
    }
    let handle = r#"{"handle":"1","stage":"read","kind":"x","host":"engine","url":"/","started_at_ms":0,"state":"running","stage_elapsed_ms":18446744073709551615}"#;
    wire::<WorkHandle>(40, 40, handle);
    let full = handle.replace(
        "}",
        r#","verdict":{"findings":[],"text":"\uD834\uDD1E","result":true}}"#,
    );
    wire::<WorkHandle>(41, 40, &full);
    wire::<WorkHandle>(
        42,
        40,
        &handle.replace("18446744073709551615", "18446744073709551616"),
    );
    wire::<WorkHandle>(43, 40, &handle.replace("\"stage\"", "\"lost\""));
    wire::<WorkHandle>(44, 40, &handle.replace("\"x\"", "false"));
    wire::<OpenVerdict>(45, 41, r#"{"result":null,"findings":[],"text":"ok"}"#);
    wire::<OpenVerdict>(46, 41, r#"{"text":"ok","findings":[]}"#);
    wire::<Answer>(47, 37, &format!(r#"{{"handles":[{handle},{full}]}}"#));
    wire::<Answer>(
        48,
        37,
        r#"{"edited":{"diff":["x"],"design":"a","host":{},"edit":"b"}}"#,
    );
    wire::<Reply>(
        49,
        35,
        r#"{"seq":5,"checkpoint":"ok","result":{"Ok":{"typed":false}}}"#,
    );
    wire::<Why>(
        50,
        74,
        r#"{"provenance_expired":{"cap_bytes":100,"ticket":1,"uncertain":false}}"#,
    );
    wire::<Why>(
        51,
        74,
        r#"{"provenance_expired":{"cap_bytes":100,"ticket":1,"uncertain":true,"generation":2}}"#,
    );
    wire::<OpenVerdict>(
        52,
        41,
        r#"{"result": { "z": [null, 2.5, false], "a": 0, "a": "x" }, "text":"ok", "findings":[]}"#,
    );
    let diagnostic = r#"{"message":"oops","class":"usage","severity":"error","id":"abc","related":[],"fixes":[],"doc":"help","consequences":[]}"#;
    let finding = format!(r#"{{"result":-1,"text":"blocked","findings":[{diagnostic}]}}"#);
    wire::<OpenVerdict>(53, 41, &finding);
    wire::<OpenVerdict>(54, 41, &finding.replace("usage", "unknown"));
    wire::<OpenVerdict>(55, 41, &finding.replace("\"fixes\"", "\"lost_key\""));
    wire::<OpenVerdict>(56, 41, &finding.replace("\"oops\"", "false"));
    wire::<OpenVerdict>(
        57,
        41,
        &finding.replace("[]}", &format!("[{diagnostic}]}}")),
    );
    wire::<OpenVerdict>(58, 41, r#"[true,"ok",[]]"#);
    wire::<OpenVerdict>(59, 41, r#"[true,"ok",[],0]"#);
    wire::<WorkHandle>(60, 40, r#"["h","k","host","/",0,"state","stage",1,null]"#);
    wire::<WorkHandle>(61, 40, r#"["h","k","host","/",0,"state","stage",1]"#);
    wire::<OpenVerdict>(
        62,
        41,
        r#"{"result":0,"text":"dup","text":"dup","findings":[]}"#,
    );
    wire::<WorkHandle>(63, 40, &handle.replace("\"running\"", "null"));
    wire::<WorkHandle>(64, 40, &handle.replace("\"stage\"", "\"stage2\""));
    for (i, line) in [
        b"".as_slice(),
        b"true",
        b"false\n",
        b"null",
        b"true false",
        b"{}\n",
        b"\"\xff\"",
        b"not-json",
        b"[",
        b" \n",
    ]
    .iter()
    .enumerate()
    {
        let mut c = Cursor::new(line);
        let result = match receive::<serde_json::Value>(&mut c) {
            Ok(None) => 0,
            Ok(Some(_)) => 1,
            Err(_) => -2,
        };
        println!(
            "pub fn test_read{i}() -> bool:\n\treturn sa_receive({})=={result}\n",
            lit(line)
        );
    }
    let mut dst = vec![];
    send(&mut dst, &true).unwrap();
    println!(
        "pub fn test_send() -> bool:\n\tvar dst: FixedArray[u8, 5]=fixed_new()\n\treturn sa_send(value: b\"true\", edit line: dst.as_mut_slice())==5 and dst.as_slice().eq_at(0, {})\n",
        lit(dst)
    );
}
fn constructor() {
    let r = Refused::new(Code::EditRefused, "reason");
    println!(
        "pub fn test_refused() -> bool:\n\tvar dst: FixedArray[u8, 6]=fixed_new()\n\treturn sa_refused(code: 8, message: b\"reason\", edit dst: dst.as_mut_slice())=={} and dst.as_slice().eq_at(0, {}) and SA_LONGEST_WAIT_MS=={LONGEST_WAIT_MS}\n",
        r.code as u32,
        lit(r.message)
    );
}

fn audit_cases() {
    wire::<Request>(100, 10, r#"{"seq":1,"op":{"wait":[{"settled":0},10]}}"#);
    wire::<Request>(101, 10, r#"{"seq":1,"op":{"start_verify":[null,null]}}"#);
    wire::<Ended>(102, 49, "[1,2,3,4]");
    wire::<Ended>(103, 49, "[1,2,3,4,5]");
    wire::<Noded>(104, 77, r#"["s",1,{"site":0,"keys":[]},null,null,null]"#);
    wire::<DeliveryReport>(105, 39, r#"["Queued"]"#);
    wire::<Op>(106, 11, r#"{"start_verify":[4294967295,null]}"#);
    wire::<Op>(107, 11, r#"{"start_verify":[4294967296,null]}"#);
    wire::<Op>(108, 11, r#"{"start_verify":[null]}"#);
    wire::<Op>(109, 11, r#"{"start_verify":[null,null,null,null]}"#);
    wire::<Op>(110, 11, r#"{"wait":[{"settled":0}]}"#);
    wire::<Ended>(111, 49, "[1,2,3]");
    wire::<Ended>(112, 49, r#"[1,2,3,4,0,"disk"]"#);
    wire::<Noded>(113, 77, r#"["s",1,{"site":0,"keys":[]},null,null]"#);
    wire::<DeliveryReport>(114, 39, r#"["Queued","bad",false]"#);
    wire::<Until>(
        115,
        31,
        r#"{"state":{"expression":"x","plan":[0,255],"names":[],"read":{"paths":[],"schema":"s"}}}"#,
    );
    wire::<Until>(
        116,
        31,
        r#"{"state":{"expression":"x","plan":[256],"names":[],"read":{"paths":[],"schema":"s"}}}"#,
    );
    wire::<ProvenanceExpired>(117, 75, "[1,null,3]");
    wire::<ProvenanceExpired>(118, 75, "[1,null]");
    for (i, prefix) in [
        r"\u006eode 7",
        r"n\u006fde 7",
        r"node\u00207",
        r"\u006e\u006f\u0064\u0065\u0020",
        r"node\u00a07",
        r"node",
        r"n\u006fdeX",
    ]
    .iter()
    .enumerate()
    {
        let src = format!(
            r#"{{"node":{{"subject":"{prefix}","node":7,"mount":{{"site":1,"keys":[]}},"declared":null,"mounted":null,"handler":null}}}}"#
        );
        let expected = serde_json::from_str::<Why>(&src).unwrap().to_string();
        println!(
            "pub fn test_escaped_node_{i}() -> bool:\n\tvar buf: FixedArray[u8, 256]=fixed_new()\n\tlet n=sa_display(kind: 6, s: {}, edit dst: buf.as_mut_slice())\n\treturn n=={} and buf.as_slice().eq_at(0, {})\n",
            lit(src),
            expected.len(),
            lit(expected)
        );
    }
}

fn send_vector<T: serde::Serialize>(id: usize, kind: u32, value: &T) {
    let mut bytes = Vec::new();
    send(&mut bytes, value).unwrap();
    let src = lit(&bytes[..bytes.len() - 1]);
    let line = lit(&bytes);
    let len = bytes.len();
    let output_kind = kind | (1 << 31);
    println!(
        "pub fn test_send_depth_{id}() -> bool:\n\tvar buf: FixedArray[u8, 1024]=fixed_new()\n\tvar line: FixedArray[u8, 1024]=fixed_new()\n\tlet n=sa_wire(kind: {output_kind}, s: {src}, edit dst: buf.as_mut_slice())\n\tif n!={}: return false\n\tif sa_send(value: buf.as_slice().take(as_u32(n)), edit line: line.as_mut_slice())!={len}: return false\n\treturn line.as_slice().eq_at(0, {line})\n",
        len - 1
    );
}

fn second_audit() {
    for (i, depth) in [126, 127, 128, 129, 200].into_iter().enumerate() {
        let value = (0..depth).fold(serde_json::json!(1), |v, _| {
            serde_json::Value::Array(vec![v])
        });
        send_vector(i * 2, 0, &value);
        send_vector(
            i * 2 + 1,
            41,
            &OpenVerdict {
                result: value,
                text: "t".into(),
                findings: vec![],
            },
        );
    }
    for (i, op) in [
        r#"{"design":null}"#,
        r#"{"design":[]}"#,
        r#"{"design":0}"#,
        r#"{"close":{}}"#,
        r#"{"record":{"last":true}}"#,
    ]
    .iter()
    .enumerate()
    {
        wire::<Request>(124 + i, 10, &format!(r#"{{"seq":1,"op":{op}}}"#));
    }
    wire::<Request>(129, 10, "{\"seq\":1,\"op\":{\"mounted\":[1,2\n");
}

fn fifth_audit() {
    let row = r#"["E1","finding","error","m",null,null,null,null,[],null,[],"d",[]]"#;
    let verdict = format!(r#"{{"result":1,"text":"t","findings":[{row}]}}"#);
    let nested = format!(
        r#"{{"result":1,"text":"t","findings":[{{"id":"outer","class":"finding","severity":"error","message":"m","related":[],"fixes":[],"doc":"d","consequences":[{row}]}}]}}"#
    );
    let handle = format!(
        r#"{{"handle":"1","kind":"x","host":"engine","url":"/","started_at_ms":0,"state":"running","stage":"read","stage_elapsed_ms":12,"verdict":{verdict}}}"#
    );
    let reply =
        format!(r#"{{"seq":1,"checkpoint":"c","result":{{"Ok":{{"open_done":{verdict}}}}}}}"#);
    for (i, end) in ["", "\n"].iter().enumerate() {
        let start = 200 + 10 * i;
        wire::<OpenVerdict>(start, 41, &format!("{verdict}{end}"));
        wire::<OpenVerdict>(start + 1, 41, &format!("{nested}{end}"));
        wire::<WorkHandle>(start + 2, 40, &format!("{handle}{end}"));
        wire::<Reply>(start + 3, 35, &format!("{reply}{end}"));
        for (j, token) in ["0", "0.5", "0e0", "0.0", "1", "0E+1"].iter().enumerate() {
            let frame = format!(
                r#"{{"unsaved":1,"refused":2,"unconfirmed":3,"within_ms":4,"unstored_replies":{token}}}{end}"#
            );
            wire::<Ended>(start + 4 + j, 49, &frame);
        }
    }
    wire::<Ended>(220, 49, "[1,2,3,4,0,null,7]");
    wire::<Ended>(221, 49, "[1,2,3,4,0,null]");
    wire::<Ended>(222, 49, "[1,2,3,4,0.5]");
    wire::<Ended>(223, 49, "[1,2,3,4,0e0]");
    wire::<Ended>(224, 49, "[1,2,3,4,0.0]");
}
