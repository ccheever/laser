use exact_session_api::*;
use std::io::{self, Write};
struct Writer(u8, Vec<u8>);
impl Write for Writer {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        match self.0 {
            0 => Ok(0),
            1 => {
                self.0 = 2;
                Err(io::ErrorKind::Interrupted.into())
            }
            2 => {
                self.1.push(data[0]);
                Ok(1)
            }
            _ => Err(io::Error::other("write failed")),
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::other("flush failed"))
    }
}
fn main() {
    if let Some(op) = std::env::args().nth(1) {
        return entry(&op);
    }
    for token in ["0.5", "0e0", "0.0", "0E+1"] {
        for end in ["", "\nnext\n"] {
            let frame = format!(
                r#"{{"unsaved":1,"refused":2,"unconfirmed":3,"within_ms":4,"unstored_replies":{token}}}{end}"#
            );
            let mut input = frame.as_bytes();
            let err = receive::<Ended>(&mut input).unwrap_err();
            assert!(err.to_string().contains("expected usize"), "{err}");
            assert_eq!(
                input,
                if end.is_empty() {
                    &b""[..]
                } else {
                    &b"next\n"[..]
                }
            );
            println!("ended {token} {:?} {err} {input:?}", err.kind());
        }
    }
    round_two();
    number_cases();
    for mode in [0, 1, 3] {
        let mut writer = Writer(mode, vec![]);
        let err = send(&mut writer, &true).unwrap_err();
        println!("write {:?} {err} {:?}", err.kind(), writer.1);
    }
    for s in [
        r#"{"text":"x","findings":[]}"#,
        r#"{"text":"x","text":"z","result":false,"findings":[]}"#,
        r#"{"text":}"#,
        r#"{"result":0,"findings":[],"text":8}"#,
    ] {
        let err = receive::<OpenVerdict>(&mut s.as_bytes()).unwrap_err();
        println!("error {:?} {err}", err.kind());
    }
    for raw in [
        "[]",
        "[0]",
        r#"[1,"a"]"#,
        r#"[1,"a",[],0]"#,
        "true",
        "null",
        "{}",
        r#"{"text":"a","result":0,"findings":[],"unused":{"x":[1]}}"#,
    ] {
        println!(
            "verdict {:?}",
            serde_json::from_str::<OpenVerdict>(raw).map_err(|e| e.to_string())
        );
    }
    for raw in [
        r#"["h","k","a","/",0,"x","s",1]"#,
        r#"["h","k","a","/",0,"x","s",1,null]"#,
        r#"{"handle":"h","kind":"t","host":"a","url":"/","started_at_ms":0,"state":"s","stage":"z","stage_elapsed_ms":12}"#,
    ] {
        println!(
            "work {:?}",
            serde_json::from_str::<WorkHandle>(raw).map_err(|e| e.to_string())
        );
    }
    unknown_field();
}

fn unknown_field() {
    let deep = format!(
        r#"{{"text":"a","result":1,"findings":[],"extra":{}0{}}}"#,
        "[".repeat(500),
        "]".repeat(500)
    );
    let value = receive::<OpenVerdict>(&mut deep.as_bytes())
        .unwrap()
        .unwrap();
    println!("unknown {}", serde_json::to_string(&value).unwrap());
}

// One operation per process, so a call made by another operation cannot
// satisfy this one's native call requirements.
fn entry(op: &str) {
    match op {
        "api_fields" => {
            let raw = r#"{"target":false,"message":"ok"}"#;
            println!(
                "{}",
                serde_json::from_str::<EditRefused>(raw)
                    .map(|v| v.message)
                    .unwrap_or_else(|_| "missing".into())
            );
        }
        "record_order" => {
            let item = Revisions {
                engine: 1,
                presented: 2,
            };
            println!("{}", serde_json::to_string(&item).unwrap());
        }
        "visit_order" => {
            let item = OpenVerdict {
                result: 1.into(),
                text: "OK".into(),
                findings: vec![],
            };
            println!("{}", serde_json::to_string(&item).unwrap());
        }
        "visit_names" => {
            let raw = r#"{"text":"OK","result":1,"findings":[]}"#;
            println!(
                "{}",
                serde_json::from_str::<OpenVerdict>(raw)
                    .map(|v| v.text)
                    .unwrap_or_else(|_| "missing".into())
            );
        }
        "routing" => emit(&serde_json::json!([1, 2, 3, 4])),
        "zero" => {
            let item: Ended = serde_json::from_str("[1,2,3,4]").unwrap();
            println!("{}", serde_json::to_string(&item).unwrap());
        }
        "read_status" | "fill" => println!("{:?}", receive::<u64>(&mut &b"1"[..]).unwrap()),
        "write_status" => {
            let mut writer = ShortWriter::default();
            send(&mut writer, &1).unwrap();
            println!("{}", writer.flushed);
        }
        "limit" => {
            let line = vec![b'a'; 16 * 1024 * 1024 + 1];
            println!("{}", receive::<u64>(&mut &line[..]).unwrap_err());
        }
        "checkpoint" => println!("{}", checkpoint(12, 0xdead)),
        "parse_checkpoint" => println!("{:?}", parse_checkpoint("+12.+DeAd")),
        "parse_reject" => println!("{:?}", parse_checkpoint("1.g")),
        "refused" => {
            let item = Refused::new(Code::EditRefused, "failure 1");
            println!("{:?} {}", item.code, item.message);
        }
        "receive" => {
            let input = br#"{"seq":1,"op":{"wait":[{"settled":0},10]}}"#;
            let item = receive::<Request>(&mut &input[..]).unwrap().unwrap();
            println!("{}", serde_json::to_string(&item).unwrap());
        }
        "receive_ended" => {
            let raw =
                br#"{"unsaved":1,"refused":2,"unconfirmed":3,"within_ms":4,"unstored_replies":0}"#;
            let item = receive::<Ended>(&mut &raw[..]).unwrap().unwrap();
            println!("{}", serde_json::to_string(&item).unwrap());
        }
        "receive_diagnostic" => {
            let raw = br#"{"result":1,"text":"t","findings":[["E1","finding","error","m",null,null,null,null,[],null,[],"d",[]]]}"#;
            let item = receive::<OpenVerdict>(&mut &raw[..]).unwrap().unwrap();
            println!("{}", serde_json::to_string(&item).unwrap());
        }
        "receive_deep" => unknown_field(),
        "receive_handle" => {
            let item = receive::<OpenVerdict>(&mut &br#"[{"b":0,"a":1},"OK",[]]"#[..])
                .unwrap()
                .unwrap();
            println!("{}", serde_json::to_string(&item).unwrap());
        }
        "receive_record" => {
            let item =
                receive::<Noded>(&mut &br#"["s",1,{"site":0,"keys":[]},null,null,null]"#[..])
                    .unwrap()
                    .unwrap();
            println!("{}", serde_json::to_string(&item).unwrap());
        }
        "send" => {
            let item: Ended = serde_json::from_str("[1,2,3,4]").unwrap();
            let mut out = Vec::new();
            send(&mut out, &item).unwrap();
            print!("{}", String::from_utf8(out).unwrap());
        }
        "send_deep" => emit(&OpenVerdict {
            result: nested(200),
            text: "t".into(),
            findings: vec![],
        }),
        "send_value" => emit(&nested(128)),
        "send_record" => {
            let item: Noded =
                serde_json::from_str(r#"["s",1,{"site":0,"keys":[]},null,null,null]"#).unwrap();
            emit(&item);
        }
        "delivery_errors" => delivery_errors(),
        "number_sweep" => number_sweep(),
        "citation" => {
            let item = Recorded {
                turn: 1,
                checkpoint: "point".into(),
                input: Input::Back,
                arrival: None,
                handler: Handler::Router,
                writes: vec![],
                issued: vec![],
                cancelled: vec![],
                completed: None,
                commit: Commit::Accepted,
                url: "/".into(),
                revisions: Revisions::default(),
                mounted: vec![],
                unmounted: vec![],
            };
            let by = Cited::of(&item);
            println!("{} {}", by.turn, by.checkpoint);
        }
        "display" => {
            let input: Input = serde_json::from_str(r#"{"press":{"target":"demo"}}"#).unwrap();
            println!("{input}");
        }
        _ => panic!("unknown probe {op}"),
    }
}

fn nested(depth: usize) -> serde_json::Value {
    (0..depth).fold(serde_json::json!(1), |v, _| {
        serde_json::Value::Array(vec![v])
    })
}

fn send_case<T: serde::Serialize>(depth: usize, label: &str, item: &T) {
    let mut line = Vec::new();
    let result = send(&mut line, item);
    println!(
        "send {depth} {label} {result:?} {:?}",
        String::from_utf8(line).unwrap()
    );
}

fn round_two() {
    for s in [
        " {\"verdict\":true}\r\n",
        "{\"refusal\":\"x\",\"verdict\":1.0}\n",
        "[\"Qu}eued\"]\n",
    ] {
        let mut bytes = s.as_bytes();
        let err = receive::<DeliveryReport>(&mut bytes).unwrap_err();
        println!("delivery {:?} {err} {}", err.kind(), bytes.len());
    }
    for depth in [126, 127, 128, 129, 200, 512] {
        let v = nested(depth);
        send_case(depth, "value", &v);
        send_case(
            depth,
            "open",
            &OpenVerdict {
                result: v.clone(),
                text: "t".into(),
                findings: vec![],
            },
        );
        send_case(depth, "answer", &Answer::Host(v.clone()));
        send_case(
            depth,
            "op",
            &Op::Host {
                host: "h".into(),
                record: v,
            },
        );
    }
}

// An interrupted call and short writes force the adapter to use each
// offset from K. The probe reports the concatenation at the writer.
#[derive(Default)]
struct ShortWriter {
    interrupted: bool,
    bytes: Vec<u8>,
    flushed: bool,
}
impl Write for ShortWriter {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        if !self.interrupted {
            self.interrupted = true;
            return Err(io::ErrorKind::Interrupted.into());
        }
        let count = data.len().min(7);
        self.bytes.extend_from_slice(&data[..count]);
        Ok(count)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.flushed = true;
        Ok(())
    }
}
fn emit<T: serde::Serialize>(item: &T) {
    let mut writer = ShortWriter::default();
    send(&mut writer, item).unwrap();
    assert!(writer.flushed);
    io::stdout().write_all(&writer.bytes).unwrap();
}

fn delivery_errors() {
    // This same program runs against the original crate, then the adapter.
    // The derive on the original bytes supplies a local error oracle.
    let mut seed = 0x5eed123456789abcu64;
    let mut count = 0usize;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let blank = " ".repeat((seed >> 56) as usize % 31);
        let bad = match (seed >> 32) % 6 {
            0 => "true".into(),
            1 => "1.0".into(),
            2 => r#""Qu}eued""#.into(),
            3 => "[]".into(),
            4 => "null".into(),
            _ => format!(r#""unknown{seed}""#),
        };
        let src = match i % 4 {
            0 => format!(r#"{blank}{{"verdict":{bad}}}"#),
            1 => format!(r#"{{"refusal":"{seed}","verdict":{blank}{bad}}}"#),
            2 => format!("[{blank}{bad}]"),
            _ => format!(r#"{{"\u0076erdict":{blank}{bad},"refusal":null}}"#),
        };
        let line = format!("{src}\r\nnext");
        let mut bytes = line.as_bytes();
        let err = receive::<DeliveryReport>(&mut bytes).unwrap_err();
        let expected = io::Error::from(serde_json::from_str::<DeliveryReport>(&src).unwrap_err());
        assert_eq!(err.kind(), expected.kind(), "{i} {src}");
        assert_eq!(err.to_string(), expected.to_string(), "{i} {src}");
        assert_eq!(bytes, b"next", "{i} {src}");
        count += 1;
    }
    println!("{count}");
}

fn number_cases() {
    let v = OpenVerdict {
        result: serde_json::json!(26237218680.016754),
        text: "t".into(),
        findings: vec![],
    };
    send_case(0, "verdict", &v);
    send_case(0, "open_done", &Answer::OpenDone(v));
    for token in [
        "118446744073709551615",
        "118446744073709551615.0",
        "1.18446744073709551615e20",
        "-118446744073709551615",
        "26237218680.01675307002",
        r#"{"a":[118446744073709551615,{"b":null}]}"#,
    ] {
        let input = format!(r#"{{"result":{token},"text":"t","findings":[]}}"#);
        let mut line = input.as_bytes();
        let item = receive::<OpenVerdict>(&mut line).unwrap().unwrap();
        println!("verdict {token} {:?} {}", item.result, line.len());
        let handle = format!(
            r#"{{"handle":"1","stage":"read","kind":"x","host":"engine","url":"/","started_at_ms":0,"state":"running","stage_elapsed_ms":12,"verdict":{input}}}"#
        );
        let work = receive::<WorkHandle>(&mut handle.as_bytes())
            .unwrap()
            .unwrap();
        println!("work {token} {:?}", work.verdict.unwrap().result);
        let answer = format!(r#"{{"handle":{handle}}}"#);
        let value = receive::<Answer>(&mut answer.as_bytes()).unwrap().unwrap();
        println!("answer {token} {}", serde_json::to_string(&value).unwrap());
    }
}

// Compare both public directions with the original serializer and
// parser on the same tokens. A float cannot be expected to round-trip
// through a parser configured differently from the serializer.
fn number_sweep() {
    // JSON maps nonfinite floats to null. Compare the bytes before
    // decoding, then compare any numeric answer by its bit pattern.
    for value in [
        -0.0,
        0.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
        f64::MIN_POSITIVE,
    ] {
        let mut expected = serde_json::to_vec(&value).unwrap();
        expected.push(b'\n');
        let mut out = vec![];
        send(&mut out, &value).unwrap();
        assert_eq!(out, expected);
        let reference: Option<f64> = serde_json::from_slice(&expected).unwrap();
        let actual = receive::<Option<f64>>(&mut out.as_slice())
            .unwrap()
            .unwrap();
        assert_eq!(actual.map(f64::to_bits), reference.map(f64::to_bits));
    }
    let mut seed = 0x4e554d42_45525331u64;
    let mut count = 0usize;
    while count < 1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let f = f64::from_bits(seed);
        if !f.is_finite() {
            continue;
        }
        let item = OpenVerdict {
            result: serde_json::json!([f]),
            text: "t".into(),
            findings: vec![],
        };
        let mut expected = serde_json::to_vec(&item).unwrap();
        expected.push(b'\n');
        let mut out = vec![];
        send(&mut out, &item).unwrap_or_else(|e| panic!("case {count} {f:?}: {e}"));
        assert_eq!(out, expected, "case {count} {f:?}");

        let digits = format!(
            "{:019}{:06}",
            1000000000000000000 + seed % 9000000000000000000,
            seed % 1000000
        );
        let n = 16 + (count / 4) % 10;
        let sign = if seed >> 63 == 0 { "" } else { "-" };
        let token = match count % 4 {
            0 => format!("{sign}{}", &digits[..n]),
            1 => format!("{sign}{}.0", &digits[..n]),
            2 => format!(
                "{sign}{}.{}E{:+}",
                &digits[..1],
                &digits[1..n],
                (seed % 631) as i32 - 324
            ),
            _ => format!("{sign}{}.{}", &digits[..11], &digits[11..n]),
        };
        let input =
            format!(r#"{{"result":{{"a":[{token},{{"b":null}}]}},"text":"t","findings":[]}}"#);
        let rust: OpenVerdict = serde_json::from_str(&input).unwrap();
        let framed = format!("{input}\nnext");
        let mut line = framed.as_bytes();
        let actual = receive::<OpenVerdict>(&mut line)
            .unwrap_or_else(|e| panic!("case {count} {input}: {e}"))
            .unwrap();
        assert_eq!(line, b"next", "case {count} {input}");
        let bits = |v: &OpenVerdict| v.result["a"][0].as_f64().unwrap().to_bits();
        assert_eq!(bits(&actual), bits(&rust), "case {count} {input}");
        assert_eq!(actual.result, rust.result, "case {count} {input}");
        count += 1;
    }
    println!("{count}");
}
