// Fixed-width decoders need only the value and the first trailing byte.
// Use demand-zero pages for the input. No output-sized allocation.
#[allow(dead_code, unused_imports)]
mod k { include!("abi/history.rs"); }
use k as history;
use std::fmt::{self, Write};
use exact_game_core::{Refused, Player};
include!("render.rs");

struct Adapted<'a>(&'a str);
impl fmt::Display for Adapted<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        render(f, 1, 0, 0, self.0)
    }
}

// Store every non-NUL byte with its position. The omitted runs are all
// zero, so equality and total length determine every byte of the stream.
#[derive(Default, Debug, PartialEq)]
struct Sink(usize, Vec<(usize, u8)>);
impl Write for Sink {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for (i, b) in s.bytes().enumerate() {
            if b != 0 { self.1.push((self.0 + i, b)); }
        }
        self.0 += s.len();
        Ok(())
    }
}

fn main() {
    #[cfg(target_pointer_width = "64")]
    {
        let span = vec![0u8; 1usize << 32];
        let mut dst = [0; 384];
        for size in [span.len()-1, span.len()] {
            let raw = &span[..size];
            let r = k::gc_history_identity_read(raw).unwrap();
            assert_eq!((r.code,r.at), (2,16));
            assert_eq!(k::gc_history_signed_arg(raw).unwrap(), u64::MAX);
            for (tag, width) in [0,1,4,8,4,8].into_iter().enumerate() {
                let r = k::gc_history_decode(tag as u32, raw).unwrap();
                assert_eq!((r.code,r.at), (2,width));
            }
        }
        assert_eq!(k::gc_history_display(&mut dst, 1, 0, 0, &span).unwrap(), u32::MAX);
        let action = String::from_utf8(span).unwrap();
        let mut got = Sink::default();
        write!(got, "{}", Adapted(&action)).unwrap();
        let mut want = Sink::default();
        write!(want, "{}", Refused::PressLimit { player: Player(0), action }).unwrap();
        assert_eq!(got, want);
        println!("{}", got.0);
    }
    #[cfg(not(target_pointer_width = "64"))]
    println!("unavailable");
}
