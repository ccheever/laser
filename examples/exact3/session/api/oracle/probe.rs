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
