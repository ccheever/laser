//! Compile against the pinned private modules so polling stays observable.
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};
#[macro_use]
#[path = "stock/text/engine/src/work.rs"]
mod work;
#[path = "stock/text/engine/src/grapheme.rs"]
mod grapheme;

mod collections;
mod token_probe;

fn main() {
    token_probe::harvest();
    collections::harvest();
    collections::retirements();
    let mut data = vec![];
    let mut count = 0;
    for steps in [0, 1, 127, 254, 255] {
        for text in [
            "".into(),
            "x".repeat(255) + "\r\n!",
            "a".repeat(512),
            "à".repeat(256),
            "🇺🇸".repeat(259),
            "x".repeat(511) + "👩‍🚀",
        ] {
            let mut w = work::Work::default();
            w.can_wait_for_shaping = true;
            assert!(!w.due_chunk(steps));
            let mut polls = 0;
            let offsets = {
                let mut task = pin!(grapheme::boundary_steps(
                    &text,
                    text.chars().count(),
                    &mut w
                ));
                loop {
                    polls += 1;
                    if let Poll::Ready(result) =
                        task.as_mut().poll(&mut Context::from_waker(Waker::noop()))
                    {
                        break result;
                    }
                }
            };
            assert_eq!(offsets, exact_text::grapheme::boundaries(&text));
            let mut left = 1;
            while !w.due() {
                left += 1;
            }
            for n in [steps, polls, 256 - left, text.len(), offsets.len()] {
                data.extend(u32::try_from(n).unwrap().to_le_bytes());
            }
            data.extend(text.as_bytes());
            for byte in offsets {
                data.extend((byte as u32).to_le_bytes());
            }
            count += 1;
        }
    }
    std::fs::write("schedule.bin", data).unwrap();
    println!("schedule {count}");
}
