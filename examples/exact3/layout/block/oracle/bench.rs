extern crate alloc;

mod geometry {
    pub type U = exact_layout::LayoutUnit;
    pub const Z: U = U::ZERO;
}
mod stock {
    include!(concat!(env!("TMPDIR"), "/bands_source.rs"));
}
#[path = "adapter/bands.rs"]
mod port;

use exact_layout::*;
use geometry::U;
use std::{hint::black_box, time::Instant};

enum Event {
    Add(ExclusionRect),
    Query {
        origin: LayoutPoint,
        top: U,
        bottom: U,
        width: U,
        direction: Direction,
        edges: [Option<U>; 2],
        pair: (U, U),
        next: Option<U>,
    },
}

fn decode(line: &str) -> Event {
    let mut fields = line.split_whitespace();
    let op = fields.next().unwrap();
    let v: Vec<i32> = fields.map(|x| x.parse().unwrap()).collect();
    let u = |i: usize| U::from_raw(v[i]);
    if op == "add" {
        let side = [
            FloatSide::None,
            FloatSide::Left,
            FloatSide::Right,
            FloatSide::InlineStart,
            FloatSide::InlineEnd,
        ][v[0] as usize];
        return Event::Add(ExclusionRect {
            side,
            rect: LayoutRect {
                x: u(1),
                y: u(2),
                width: u(3),
                height: u(4),
            },
        });
    }
    assert_eq!(op, "query");
    Event::Query {
        origin: LayoutPoint { x: u(0), y: u(1) },
        top: u(2),
        bottom: u(3),
        width: u(4),
        direction: [Direction::Ltr, Direction::Rtl][v[5] as usize],
        edges: [
            (u(6) != U::MIN).then(|| u(6)),
            (u(7) != U::MAX).then(|| u(7)),
        ],
        pair: (u(8), u(9)),
        next: (v[10] != 0).then(|| u(11)),
    }
}

macro_rules! sweep {
    ($module:ident, $events:expr) => {{
        let start = Instant::now();
        let mut checksum = 0xcbf29ce484222325u64;
        for _ in 0..64 {
            for session in black_box($events) {
                let mut index = $module::Bands::default();
                for event in session {
                    match *event {
                        Event::Add(e) => index.add(e),
                        Event::Query {
                            origin,
                            top,
                            bottom,
                            width,
                            direction,
                            edges,
                            pair,
                            next,
                        } => {
                            let limits = index.edges(origin.y + top, origin.y + bottom);
                            let span = index.free(origin, top, bottom, width, direction);
                            let after = index.next_bottom(top);
                            assert_eq!(limits, edges);
                            assert_eq!(span, [pair]);
                            assert_eq!(after, next);
                            checksum = checksum.wrapping_mul(0x100000001b3)
                                ^ (span[0].0.raw() as u64)
                                ^ ((span[0].1.raw() as u64) << 32)
                                ^ (after.unwrap_or_default().raw() as u64);
                        }
                    }
                }
            }
        }
        println!("{} {checksum}", start.elapsed().as_nanos());
    }};
}

fn main() {
    let sessions: Vec<Vec<Event>> = include_str!("vectors.txt")
        .split("reset\n")
        .skip(1)
        .map(|s| s.lines().map(decode).collect())
        .collect();
    assert_eq!(sessions.len(), 11);
    match std::env::args().nth(1).unwrap().as_str() {
        "rust" => sweep!(stock, &sessions),
        "k" => sweep!(port, &sessions),
        _ => panic!(),
    }
}
