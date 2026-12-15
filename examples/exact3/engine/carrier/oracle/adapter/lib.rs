include!(concat!(env!("K_ABI"), "/carrier.rs"));
mod build;
mod process;

// K slice lengths and offsets are 32-bit on both back ends.
fn extent(count: usize, stride: u32, prefix: u32) -> Result<usize, String> {
    let size = ffi::base_extent(u64::try_from(count).unwrap(), stride, prefix).unwrap();
    usize::try_from(size).map_err(|_| "K slice length exceeds u32".to_string())
}

pub use build::{built, built_drawing, built_drawing_in, drawing_module, patches};
use exact_data_seam::{DataError, DataSource, Value};
use exact_engine_api::{CallFailure, CallFailureKind, Reply};
pub use process::{Carrier, Heard};
use serde::{Deserialize, Serialize};
use std::io::{BufRead, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};
#[cfg(exact_canvas_draw)]
mod drawing;
#[cfg(exact_canvas_draw)]
pub use drawing::{DrawCarrier, DrawWork};
#[cfg(exact_canvas_draw)]
pub use exact_data_seam::DataSource as DrawingSource;

pub const MARK: &str = "exact-carrier ";
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Asked {
    pub key: u64,
    pub source: String,
    pub args: Vec<u8>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Answered {
    pub key: u64,
    pub reply: Reply,
}
pub struct Adapter<D>(pub D);

fn failure_kind(id: u32) -> CallFailureKind {
    match id {
        1 => CallFailureKind::UnknownSource,
        2 => CallFailureKind::BadArguments,
        3 => CallFailureKind::Unavailable,
        _ => unreachable!(),
    }
}
fn list(bytes: &[u8]) -> Option<u32> {
    extent(bytes.len(), 1, 0).ok()?;
    let mut meta = [0; 4];
    let status = ffi::ec_args(bytes, false, &mut [], &mut meta).unwrap();
    (status == 0 && meta[1] != u32::MAX).then_some(meta[1])
}
impl<D: DataSource> Adapter<D> {
    pub fn answer(&mut self, source: &str, args: &[u8]) -> Reply {
        let valid = list(args).is_some();
        let (event, why) = match ffi::ec_answer(valid, 0).unwrap() {
            4 => {
                let Value::List(items) = Value::from_bytes(args).unwrap() else {
                    unreachable!()
                };
                match catch_unwind(AssertUnwindSafe(|| self.0.query(source, &items))) {
                    Ok(Ok(v)) => (1, v.to_bytes()),
                    Ok(Err(e)) => (
                        match e {
                            DataError::UnknownSource(_) => 2,
                            DataError::BadArguments(_) => 3,
                            _ => 4,
                        },
                        e.to_string().into_bytes(),
                    ),
                    Err(p) => (
                        5,
                        p.downcast_ref::<&str>()
                            .copied()
                            .or_else(|| p.downcast_ref::<String>().map(String::as_str))
                            .unwrap_or_default()
                            .as_bytes()
                            .to_vec(),
                    ),
                }
            }
            _ => (0, vec![]),
        };
        let kind = ffi::ec_answer(valid, event).unwrap();
        if kind == 0 {
            return Reply::Called(Ok(why));
        }
        let Ok(cap) = extent(source.len() + why.len(), 1, 64) else {
            return Reply::Called(Err(CallFailure {
                kind: CallFailureKind::Unavailable,
                message: "K slice length exceeds u32".into(),
            }));
        };
        let mut message = vec![0; cap];
        let n = ffi::ec_failure(source.as_bytes(), &why, event, &mut message).unwrap();
        message.truncate(n as usize);
        Reply::Called(Err(CallFailure {
            kind: failure_kind(kind),
            message: String::from_utf8(message).unwrap(),
        }))
    }
}
pub fn args_json(args: &[u8]) -> String {
    let cap = match extent(args.len(), 8, 384) {
        Ok(n) => n,
        Err(e) => return e,
    };
    let mut dst = vec![0; cap];
    loop {
        let n = ffi::ec_listing(args, &mut dst).unwrap();
        if n != u32::MAX {
            dst.truncate(n as usize);
            return String::from_utf8(dst).unwrap();
        }
        // A finite subnormal may expand to hundreds of decimal places.
        match extent(dst.len(), 2, 0) {
            Ok(next) => dst.resize(next, 0),
            Err(e) => return e,
        }
    }
}

pub fn serve<D: DataSource>(data: D) {
    serve_on(data, std::io::stdin().lock(), std::io::stdout().lock())
}
fn unpack(line: &str, reply: bool) -> (u32, u64, String, Vec<u8>) {
    let n = line.len();
    let Ok(cap) = extent(n, 4, 4) else {
        return (u32::MAX, 0, "K slice length exceeds u32".into(), vec![]);
    };
    let mut text = vec![0; n];
    let mut bytes = vec![0; n];
    let mut meta = [0; 3];
    let tag = ffi::ec_unpack(
        line.as_bytes(),
        reply,
        &mut vec![0; n],
        &mut vec![0; cap],
        &mut text,
        &mut bytes,
        &mut meta,
    )
    .unwrap();
    text.truncate(meta[1] as usize);
    bytes.truncate(meta[2] as usize);
    (tag, meta[0], String::from_utf8(text).unwrap(), bytes)
}
fn answered(line: &str) -> Result<Answered, String> {
    let (tag, key, message, data) = unpack(line, true);
    let reply = match tag {
        u32::MAX => return Err(message),
        2 => Ok(data),
        3..=5 => Err(CallFailure {
            kind: failure_kind(tag - 2),
            message,
        }),
        6 => return serde_json::from_str(line).map_err(|e| e.to_string()),
        _ => {
            return Err(serde_json::from_str::<Answered>(line)
                .err()
                .map(|e| e.to_string())
                .unwrap_or_else(|| "invalid reply".into()))
        }
    };
    Ok(Answered {
        key,
        reply: Reply::Called(reply),
    })
}
fn encode(key: u64, reply: Reply) -> Vec<u8> {
    let (kind, data) = match reply {
        Reply::Called(Ok(bytes)) => (0, bytes),
        Reply::Called(Err(e)) => (e.kind as u32 + 1, e.message.into_bytes()),
        _ => unreachable!(),
    };
    let mut wire = vec![0; extent(data.len(), 6, 160).expect("an answer encodes")];
    let n = ffi::ec_answer_line(key, kind, &data, &mut wire).unwrap();
    assert_ne!(n, u32::MAX);
    wire.truncate(n as usize);
    wire
}
pub fn serve_on<D: DataSource>(data: D, input: impl BufRead, mut output: impl Write) {
    let mut calls = Adapter(data);
    let mut lines = input.lines();
    let mut command = ffi::ec_serve(0, true).unwrap();
    let mut call = None;
    let mut wire = vec![];
    let mut error = String::new();
    loop {
        let ok = match command {
            1 => match lines.next() {
                None => return,
                Some(Err(e)) => {
                    error = e.to_string();
                    false
                }
                Some(Ok(line)) => {
                    let (tag, key, source, args) = unpack(&line, false);
                    if tag == u32::MAX {
                        error = source.clone()
                    } else if tag != 1 {
                        error = serde_json::from_str::<Asked>(&line)
                            .err()
                            .map(|e| e.to_string())
                            .unwrap_or_default()
                    }
                    call = Some(Asked { key, source, args });
                    tag == 1
                }
            },
            2 => {
                let a = call.take().unwrap();
                wire = encode(a.key, calls.answer(&a.source, &a.args));
                true
            }
            3 => output.write_all(&wire).is_ok(),
            4 => output.flush().is_ok(),
            5 => return eprintln!("{}", process::report(11, &error)),
            _ => return,
        };
        command = ffi::ec_serve(command, ok).unwrap()
    }
}
#[cfg(exact_canvas_draw)]
pub fn serve_drawing(data: impl DataSource) {
    let mut output = std::io::stdout().lock();
    output.write_all(b"[").unwrap();
    for (i, (name, arity)) in data.canvas_surfaces().into_iter().enumerate() {
        let mut buf = vec![0; extent(name.len(), 6, 32).expect("drawer roster encodes")];
        let n = ffi::ec_surface(
            name.as_bytes(),
            u64::try_from(arity).unwrap(),
            i == 0,
            &mut buf,
        )
        .unwrap();
        output.write_all(&buf[..n as usize]).unwrap();
    }
    output.write_all(b"]\n").unwrap()
}

#[test]
fn ignored_deep_fields_through_carrier() {
    for n in [126, 127, 128, 1024] {
        let extra = format!("{}0{}", "[".repeat(n), "]".repeat(n));
        let call = format!(r#"{{"key":1,"source":"s","args":[],"extra":{extra}}}"#);
        let reply = format!(r#"{{"key":1,"reply":{{"Called":{{"Ok":[]}}}},"extra":{extra}}}"#);
        assert_eq!(unpack(&call, false), (1, 1, "s".into(), vec![]));
        assert_eq!(
            answered(&reply).unwrap(),
            serde_json::from_str(&reply).unwrap()
        );
    }
}
