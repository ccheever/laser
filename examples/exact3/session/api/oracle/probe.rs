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
