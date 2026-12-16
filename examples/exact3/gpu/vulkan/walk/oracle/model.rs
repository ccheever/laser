// Staged as a child of the unmodified portable presentation sample.
use super::*;
use ffi::Point;
use presentation_model::{Answer, Call, Event, State};
use std::collections::BTreeSet;
use std::io::Write;
use vk::Result as R;

struct Driver {
    start: State,
    vectors: std::cell::RefCell<BTreeSet<String>>,
    trace: std::cell::RefCell<std::io::BufWriter<std::fs::File>>,
    checks: std::cell::Cell<usize>,
}

enum Seed {
    None,
}

// Preserve each comparison in order. Only the three-arm replay of
// identical independent loans is deduplicated.
macro_rules! compare_walk {
    ($root:expr, $entry:ident, $before:expr, $after:expr, $status:expr) => {{
        let before = $before;
        let mut actual = before;
        let expected = $after;
        let status = bridge::$entry(&mut actual).unwrap();
        assert_eq!(
            (status, actual),
            ($status, expected),
            "walk {} {before:?}",
            stringify!($entry)
        );
        let line = format!(
            "[\"{}\",{before:?},{expected:?},{status}]",
            stringify!($entry)
        );
        writeln!($root.trace.borrow_mut(), "{line}").unwrap();
        $root.vectors.borrow_mut().insert(line);
        $root.checks.set($root.checks.get() + 1);
        actual
    }};
}

fn gate(root: &Driver, s: State) -> [u64; 5] {
    let q = [
        s.generation as u64,
        s.loss.is_some() as u64,
        s.idle_pending as u64,
        77,
        88,
    ];
    let mut expected = q;
    expected[4] = u64::from(!s.idle_pending);
    let status = if s.loss.is_none() {
        1
    } else if let Some(next) = s.generation.checked_add(1) {
        expected[3] = next as u64;
        0
    } else {
        2
    };
    compare_walk!(root, gv_walk_gate, q, expected, status)
}

fn native(root: &Driver, point: Point, r: R, lost: bool) {
    let q = [
        point as u64,
        r.as_raw() as u32 as u64,
        lost as u64,
        99,
        99,
        99,
    ];
    let cx = ffi::Context::new(Default::default());
    cx.native_loss.set(lost);
    cx.observe(r);
    let now = cx.native_loss.get();
    let expected = [q[0], q[1], now as u64, q[0], q[1], (now != lost) as u64];
    compare_walk!(
        root,
        gv_walk_result,
        q,
        expected,
        ffi::Error::from(r).lost() as u32
    );
}

fn present_result(root: &Driver, s: State, event: Event, after: State) {
    let Some(surface) = after.windows[event.window] else {
        return;
    };
    let Some(c) = surface.current else { return };
    let old = s.windows[event.window]
        .and_then(|w| w.current)
        .unwrap_or_default();
    let result = match (event.first, event.deal) {
        (Some((Point::Present, _, r)), _) | (_, Some((Point::Present, r))) => r,
        (_, None) if c != old && c.queued => R::SUCCESS,
        (_, Some((Point::Acquire, R::SUBOPTIMAL_KHR))) => R::SUCCESS,
        _ => return,
    };
    // The driver reports SUBOPTIMAL as Ok(true).
    let error = !matches!(result, R::SUCCESS | R::SUBOPTIMAL_KHR);
    let q = [
        error as u64,
        if error {
            result.as_raw() as u32 as u64
        } else {
            0
        },
        s.fenced as u64,
        99,
        99,
    ];
    let mut expected = q;
    let image = after.image(presentation_model::Chain {
        holding_image: true,
        ..c
    });
    expected[3] = (c.fences >> image) & 1;
    expected[4] = c.holding_image as u64;
    let status = crate::surface_boundary::queued(&if error {
        Err(result)
    } else {
        Ok(result == R::SUBOPTIMAL_KHR)
    }) as u32;
    compare_walk!(root, gv_present_queued, q, expected, status);
}

fn step(root: &Driver, state: &mut State, event: Event) {
    if !state.busy && event.call == Call::Frame && matches!(event.deal, Some((Point::Wait, _))) {
        state.busy = true;
    }
    let before = *state;
    let answer = state.step(event);
    state.check(before, event, answer).unwrap();
    writeln!(root.trace.borrow_mut(), "{event:?} {answer:?} {state:?}").unwrap();
    let next = gate(root, before);
    if matches!(event.call, Call::Recover | Call::RecoverResized) && answer == Answer::Success {
        assert_eq!(next[3], state.generation as u64);
        assert_eq!(next[4], 1);
    }
    if before.busy && matches!(event.call, Call::Frame | Call::Present) {
        flight::slots(root, 2);
        if !state.busy {
            flight::slots(root, 1);
        } else if let Some((Point::Completed, r)) = event.deal {
            flight::slots(root, r.as_raw() as u32 as u64);
        }
    }
    let lost = before.loss == Some(R::ERROR_DEVICE_LOST);
    if let Some((p, _, r)) = event.first {
        native(root, p, r, lost);
    }
    if let Some((p, r)) = event.deal {
        native(root, p, r, lost);
    }
    if event.call == Call::Present {
        present_result(root, before, event, *state);
    }
    for (id, window) in before.windows.into_iter().enumerate() {
        let Some(prev) = window else { continue };
        let Some(old) = prev.current.filter(|c| c.used) else {
            continue;
        };
        let Some(new) = state.windows[id] else {
            continue;
        };
        let Some(current) = new.current else { continue };
        if before.generation == state.generation && old.revision != current.revision {
            let q = [
                id as u64,
                old.revision as u64,
                u32::MAX as u64,
                prev.status as u64,
                current.revision as u64,
            ];
            let expected = [q[0], q[4], new.retired.unwrap().revision as u64, 0, q[4]];
            compare_walk!(root, gv_walk_install, q, expected, 1);
        }
    }
}

fn replay(root: &Driver, path: &[Event], _: Seed) -> Result<(), String> {
    let mut state = root.start;
    for &event in path {
        step(root, &mut state, event);
    }
    Ok(())
}

fn late_idle(root: &Driver, close: Call) -> Result<(), String> {
    let mut state = root.start;
    state.windows[0] = state.windows[1];
    state.busy = false;
    state.loss = Some(R::TIMEOUT);
    state.idle_pending = true;
    step(root, &mut state, event(close, 0, None));
    if close == Call::Drop {
        assert!(state.abandoned);
    } else {
        assert!(state.loss.is_some());
        state.idle_pending = false;
        step(root, &mut state, event(Call::Recover, 0, None));
        assert_eq!(state.generation, root.start.generation + 1);
    }
    Ok(())
}

#[test]
fn prefixes() {
    let mut root = Driver {
        start: State::start(),
        vectors: Default::default(),
        checks: Default::default(),
        trace: std::cell::RefCell::new(std::io::BufWriter::new(
            std::fs::File::create(std::env::var("GV_TRACE").unwrap()).unwrap(),
        )),
    };
    for (fenced, images, order) in [
        (true, 3, [0, 1, 2]),
        (false, 3, [0, 1, 2]),
        (true, 2, [1, 1, 0]),
        (true, 64, [63, 0, 63]),
    ] {
        root.start = State {
            busy: !fenced,
            ..State::with_images(fenced, images, order)
        };
        let mut reading = Reading::default();
        let mut states = BTreeSet::new();
        let depth = if images == 64 { 1 } else { DEPTH };
        let count = count_states(root.start, depth, &mut states);
        visit(&root, root.start, &mut vec![], depth, &mut reading);
        assert_eq!(reading.sequences + 1, count);
        assert_eq!(reading.states, states);
        let mut compounds = 0;
        for first in root.start.events().into_iter().filter(|_| depth == 2) {
            for e in root.start.continuations(first) {
                let mut s = root.start;
                s.step(e);
                visit(&root, s, &mut vec![e], 1, &mut reading);
                compounds += 1;
            }
        }
        assert_eq!(reading.differences, 0);
        let paths = walk(&root);
        println!(
            "walk-count {fenced} {images} {} {} {} {compounds} {} {}",
            root.start.events().len(),
            count - 1,
            reading.states.len(),
            reading.abandonments,
            paths.len()
        );
        for (label, result) in paths {
            assert!(result.is_ok(), "{label} {result:?}");
        }
    }
    root.start = State::start();
    seeds(&root);
    flight::faults(&root);
    let mut s = State::start();
    for generation in [0, u32::MAX - 1, u32::MAX] {
        s.generation = generation;
        for loss in [None, Some(R::TIMEOUT)] {
            s.loss = loss;
            gate(&root, s);
        }
    }
    let mut seed = 0xdecafbad_u32;
    for _ in 0..256 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        native(
            &root,
            Point::Present,
            R::from_raw(seed as i32),
            seed & 1 != 0,
        );
    }
    let mut file = std::fs::File::create(std::env::var("GV_ROWS").unwrap()).unwrap();
    for v in root.vectors.into_inner() {
        writeln!(file, "{v}").unwrap();
    }
    println!("walk-checks {}", root.checks.get());
}
