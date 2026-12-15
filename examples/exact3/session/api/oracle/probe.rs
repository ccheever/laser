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
    unknown_field();
}

fn unknown_field() {
    let deep = format!(
        r#"{{"text":"a","result":0,"findings":[],"extra":{}0{}}}"#,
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
        "receive" => {
            let input = br#"{"seq":1,"op":{"wait":[{"settled":0},10]}}"#;
            let item = receive::<Request>(&mut &input[..]).unwrap().unwrap();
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
        let handle = format!(r#"{{"handle":"1","stage":"read","kind":"x","host":"engine","url":"/","started_at_ms":0,"state":"running","stage_elapsed_ms":12,"verdict":{input}}}"#);
        let work = receive::<WorkHandle>(&mut handle.as_bytes()).unwrap().unwrap();
        println!("work {token} {:?}",work.verdict.unwrap().result);
        let answer = format!(r#"{{"handle":{handle}}}"#);
        let value = receive::<Answer>(&mut answer.as_bytes()).unwrap().unwrap();
        println!("answer {token} {}",serde_json::to_string(&value).unwrap());
    }
}
