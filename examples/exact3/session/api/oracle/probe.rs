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
