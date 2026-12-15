// The test fixture and library effects are opaque to the wasm example.
// This binary compares a K driver and the pinned Rust exports in one process.
#[path = "tests/malformed/cases.rs"]
mod cases;
#[path = "tests/legacy/game.rs"]
mod game;
#[path = "examples/replay_wasm.rs"]
mod stock;
use exact_game_core::Identity;
use exact_game_replay::{Capsule, Replay};
use grbindings::ffi::{gr_example, gr_example_field, gr_example_reply, GrExample};

fn begin(op: u32, i: u32, count: u32) -> GrExample {
    gr_example(
        op,
        i,
        count,
        exact_game_core::data::shown("names").as_bytes(),
    )
    .unwrap()
}
fn run_legacy() -> GrExample {
    let bytes = cases::unhex(include_str!("tests/fixtures/legacy-input.capsule.hex"));
    let mut q = begin(5, 0, 0);
    let mut capsule = None;
    let mut text = None;
    let mut play = None;
    loop {
        let mut encoded = vec![];
        let mut n = 0;
        let reply = match q.request {
            0 => return q,
            1 => Capsule::decode(&bytes).map(|c| capsule = Some(c)),
            2 => capsule.as_ref().unwrap().to_text().map(|s| text = Some(s)),
            3 => Capsule::from_text(text.as_ref().unwrap()).map(|c| encoded = c.encode()),
            4 => Replay::open::<game::Legacy>(capsule.as_ref().unwrap(), Identity::default())
                .map(|p| play = Some(p)),
            5 => {
                let end = capsule.as_ref().unwrap().end_tick();
                n = end.0;
                play.as_mut().unwrap().step_to(end)
            }
            6 => {
                n = play.as_ref().unwrap().sim().hash();
                Ok(())
            }
            _ => unreachable!(),
        };
        q = gr_example_reply(
            &q,
            reply.err().map_or("", |e| e.code()).as_bytes(),
            n,
            &bytes,
            &encoded,
        )
        .unwrap();
    }
}

fn main() {
    for n in 0..=0x10ffff {
        if let Some(ch) = char::from_u32(n) {
            assert_eq!(grbindings::ffi::base_whitespace(n).unwrap(), ch.is_whitespace(), "U+{n:04X}");
        }
    }
    let table = cases::cases();
    let count = u32::try_from(table.len()).unwrap();
    assert_eq!(begin(0, 0, count).value, stock::replay_cases() as u64);
    assert_eq!(begin(1, 0, count).value, stock::replay_names() as u64);
    for i in 0..count {
        for op in [2, 3, 4] {
            let q = begin(op, i, count);
            let c = &table[q.index as usize];
            match q.request {
                10 => assert_eq!(
                    gr_example_field(&q, c.code.as_bytes(), c.text).unwrap(),
                    stock::replay_case_expected(i)
                ),
                11 => assert_eq!(
                    gr_example_field(&q, c.code.as_bytes(), c.text).unwrap(),
                    stock::replay_case_text(i)
                ),
                7 => {
                    let code = cases::outcome(c).unwrap_or("");
                    assert_eq!(
                        gr_example_reply(&q, code.as_bytes(), 0, &[], &[])
                            .unwrap()
                            .code,
                        stock::replay_case(i)
                    );
                }
                _ => unreachable!(),
            }
        }
    }
    let result = run_legacy();
    assert_eq!(result.value, stock::replay_legacy());
    assert_eq!(result.code, stock::replay_legacy_code());
    for i in 0..3 {
        let q = begin(6, i, 0);
        assert_eq!(q.request, 8);
        let growth = [
            cases::Growth::Boundaries,
            cases::Growth::Frames,
            cases::Growth::Saves,
        ];
        let (code, n) = cases::across_limit(growth[q.index as usize], false).unwrap_or(("", 0));
        assert_eq!(
            gr_example_reply(&q, code.as_bytes(), n, &[], &[])
                .unwrap()
                .value as i64,
            stock::replay_limit(i)
        );
    }
    let q = begin(7, 0, 0);
    assert_eq!(q.request, 9);
    let code = cases::over_limit_start().unwrap_or("");
    assert_eq!(
        gr_example_reply(&q, code.as_bytes(), 0, &[], &[])
            .unwrap()
            .code,
        stock::replay_start_limit()
    );
    println!(
        "example {} cases, legacy, 3 growth limits, starting limit, whitespace on all 1112064 scalars",
        count
    );
}
