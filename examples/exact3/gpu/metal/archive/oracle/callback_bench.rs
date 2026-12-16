// Replace only the SDK and filesystem observations. Both paths format
// errors and process the same retained token and nested result.
use std::hint::black_box;
mod gm_callbacks {
    include!(concat!(env!("GM_WORK"), "/abi/gm_callbacks.rs"));
}

#[derive(Debug, PartialEq)]
// UNSAVED
// ADAPTER

type Opened = Result<Result<u64, String>, String>;

mod ffi {
    pub fn native<T>(_: &str, f: impl FnOnce() -> T) -> T { f() }
    pub fn error_text(_: Option<&u8>) -> &'static str { "serializer" }
    pub fn consumed_payload_refusal(error: &u8) -> bool { error & 4 != 0 }
}

struct Stage(u8);
impl Stage {
    fn join(&self, name: &str) -> u8 {
        assert_eq!(name, "probe");
        self.0
    }
}
const MAGIC: &[u8] = b"EXMTLAR2";
mod fs {
    pub fn write(stage: u8, _: &[u8]) -> Result<(), &'static str> {
        if stage & 2 == 0 { Ok(()) } else { Err("stage") }
    }
}
fn serialize(raw: u8, _: &()) -> Result<(), u8> {
    if raw & 1 == 0 { Ok(()) } else { Err(raw) }
}

// PATHS

fn opened(i: u64) -> Opened {
    match i % 3 {
        0 => Ok(Ok(u64::MAX - i)),
        1 => Ok(Err("refusal".into())),
        _ => Err("exception".into()),
    }
}

fn main() {
    for i in 0..24 {
        assert_eq!(stock_open(opened(i)), joined_open(opened(i)));
        assert_eq!(stock_save(i as u8), joined_save(i as u8));
    }
    let k = std::env::args().nth(1).unwrap() == "K";
    let mut sum = 0u64;
    let n = 240_000;
    let start = std::time::Instant::now();
    for i in 0..n {
        let open = black_box(opened(i));
        let bits = black_box((i & 7) as u8);
        let (loaded, saved) = if k {
            (joined_open(open), joined_save(bits))
        } else {
            (stock_open(open), stock_save(bits))
        };
        let tag = match black_box(saved) {
            Ok(()) => 0,
            Err(Unsaved::Refused(text)) => 1 + text.len() as u64,
            Err(Unsaved::Failed(text)) => 2 + text.len() as u64,
        };
        sum = sum.rotate_left(3) ^ black_box(loaded).unwrap().unwrap_or(0) ^ tag;
    }
    println!("{n} {n} {sum} {}", start.elapsed().as_nanos());
}
