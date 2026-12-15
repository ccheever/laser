use super::{draw, edit, snapshot};
use exact_core::table_work::TableWork;
use exact_core::vm::action::{held_bits, ActionFault, ValueError};

pub fn table() {
    let debug = cfg!(debug_assertions);
    let work = TableWork::default();
    let mut seed = 0xfe039;
    let mut bytes = vec![];
    for i in 0..105 {
        let field = if i < 21 {
            i
        } else {
            draw(&mut seed) as usize % 21
        };
        let x = if i == 0 {
            u64::MAX
        } else {
            (draw(&mut seed) as u64) << 32 | draw(&mut seed) as u64
        };
        let mut called = false;
        let before = work.read();
        work.count(|c| {
            assert_eq!(*c, before);
            called = true;
            edit(c, field, x);
        });
        bytes.extend([debug as u8, called as u8, field as u8]);
        bytes.extend(x.to_le_bytes());
        for v in snapshot(work.read()) {
            bytes.extend(v.to_le_bytes());
        }
    }
    std::fs::write(if debug { "debug.bin" } else { "release.bin" }, bytes).unwrap();
    println!("Rust table debug={debug} 105 snapshots");
}

pub fn actions() {
    let mut seed = 0xace579;
    let mut inputs = vec![
        0,
        1,
        0x7ff0000000000000,
        0xfff0000000000000,
        0x7ff0000000000001,
        0xfffe000000000001,
        0x7ff8000000000000,
        0x8000000000000000,
        0x7fefffffffffffff,
        0x0010000000000000,
        u64::MAX,
    ];
    for _ in 0..4096 {
        inputs.push((draw(&mut seed) as u64) << 32 | draw(&mut seed) as u64);
    }
    let bytes: Vec<_> = inputs
        .iter()
        .flat_map(|&v| [v, held_bits(f64::from_bits(v))])
        .flat_map(u64::to_le_bytes)
        .collect();
    std::fs::write("held.bin", bytes).unwrap();
    let mut cases = 0;
    let mut out = vec![];
    for i in 0..40 {
        let random: String = (0..i)
            .map(|_| char::from_u32(draw(&mut seed) % 0x110000).unwrap_or('λ'))
            .collect();
        let (a, n) = match i {
            0 => ("", ""),
            1 => ("launch", "path"),
            2 => ("ǆ\0→", "🌵e\u{301}"),
            _ => (random.as_str(), "☂"),
        };
        for (tag, err) in [
            ValueError::Type,
            ValueError::NonFinite,
            ValueError::StringTooLong,
        ]
        .into_iter()
        .enumerate()
        {
            for arg in [false, true] {
                let fault: ActionFault<(), (), ()> = if arg {
                    ActionFault::argument(err, a, n)
                } else {
                    ActionFault::write(err, n)
                };
                let (kind, action, name) = match fault {
                    ActionFault::ArgumentType { action, param } => (5, action, param),
                    ActionFault::NonFiniteValue { name } => (6, String::new(), name),
                    ActionFault::SlotType { slot } => (8, String::new(), slot),
                    ActionFault::StringTooLong { name } => (9, String::new(), name),
                    _ => unreachable!(),
                };
                out.extend([tag as u8, arg as u8, kind]);
                for s in [a, n, &action, &name] {
                    out.push(s.len().try_into().unwrap());
                    out.extend(s.as_bytes());
                }
                cases += 1;
            }
        }
    }
    std::fs::write("action.bin", out).unwrap();
    println!("Rust held {} actions {cases}", inputs.len());
}
