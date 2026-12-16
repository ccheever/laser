#![allow(dead_code, unused_imports)]
include!("tally.rs");
include!("double.rs");
mod gc {
    include!(env!("SCHEMA_ABI"));
}
mod counters {
    include!("counter.rs");
    pub fn first<const R: bool>() -> u64 {
        let mut sim = Sim::new::<Build<R>>((), 0, Identity::default()).unwrap();
        sim.edit(|world| world.capability::<Counter>().1)
    }
    pub fn pair() -> [Box<dyn Capability>; 2] {
        [Box::new(Counter("a", 1)), Box::new(Counter("b", 2))]
    }
}
mod boundary {
    include!("hooked.rs");
    pub fn pair() -> [Box<dyn Capability>; 2] {
        [Box::new(Dropper), Box::new(Probe::default())]
    }
    pub fn check() {
        for n in 0..8 {
            let mut sim = hooked();
            sim.hold_confirmation();
            sim.step(n);
            let mut expected = seen(&mut sim);
            expected.pop();
            let ticks: Vec<_> = (0..=n).collect();
            let mut log = vec![0; ticks.len()];
            let got =
                super::gc::gc_schema_session(&[4, 3], &[0, 0], &[], &[], &ticks, 0, &mut [], &mut log)
                    .unwrap();
            assert_eq!(expected, log);
            assert_eq!(got.count as usize, expected.len());
            assert_eq!(got.hook, 0);
            assert!(got.retired);
        }
        let original = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        for mode in [1, 2] {
            let mut sim = hooked();
            DROPS.set(0);
            let fault = catch_unwind(AssertUnwindSafe(|| {
                sim.edit(|world| {
                    let probe = world.capability_mut::<Probe>();
                    probe.write = mode == 1;
                    probe.panic = mode == 2;
                })
            }));
            assert!(fault.is_err());
            assert_eq!(DROPS.get(), 0);
            drop(sim);
            let got = super::gc::gc_schema_session(
                &[4, 3],
                &[0, 0],
                &[],
                &[],
                &[0, 0],
                mode,
                &mut [],
                &mut [0; 2],
            )
            .unwrap();
            assert_eq!(
                (got.hook, got.count, got.retired as u32),
                (mode, 2, DROPS.get())
            );
        }
        std::panic::set_hook(original);
    }
}
fn main() {
    let control = std::env::args().nth(1).unwrap_or_default();
    for (reverse, expected) in [
        (true, counters::first::<true>()),
        (false, counters::first::<false>()),
    ] {
        let bodies = if reverse { [2, 1] } else { [1, 2] };
        let mut got = 0;
        if control != "skip" {
            let result =
                gc::gc_schema_session(&bodies, &[0, 0], &[], &[], &[], 0, &mut [0; 16], &mut [])
                    .unwrap();
            got = result.first;
            if control == "alter" || control == "discard" {
                got ^= 8;
                eprintln!("changed first {got}");
            }
            if control == "discard" {
                got = expected;
            }
        }
        assert_eq!(got, expected);
    }
    if !control.is_empty() {
        return;
    }
    boundary::check();
    let mut seed = 0x5ca1ab1e_u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut counts = [0; 3];
    for i in 0..1_000_000 {
        let [a, b] = counters::pair();
        let [dropper, probe] = boundary::pair();
        let mut rows: [Box<dyn Capability>; 6] = [
            a,
            b,
            dropper,
            probe,
            Box::<Double>::default(),
            Box::<brittle::Tally>::default(),
        ];
        let mut order = [1u32, 2, 3, 4, 5, 6];
        for j in 1..6 {
            order.swap(j, next() as usize % (j + 1));
        }
        let mut names = Vec::new();
        let mut lengths = [0; 6];
        let mut src = Vec::new();
        let target = next() as usize % 6;
        let mut expected = (0, 0, 0, 0);
        let mut old = data::Writer::new();
        for row in &rows {
            row.save(&mut old);
        }
        for (j, &body) in order.iter().enumerate() {
            let row = &mut rows[body as usize - 1];
            names.push(row.name().len() as u8);
            names.extend_from_slice(row.name().as_bytes());
            let mut saved = data::Writer::new();
            row.save(&mut saved);
            let size = if j == target && i % 4 != 0 {
                next() as usize % 13
            } else {
                saved.as_bytes().len()
            };
            lengths[j] = size as u32;
            let at = src.len();
            src.extend(next().to_le_bytes());
            src.extend(next().to_le_bytes());
            src.truncate(at + size);
            if expected.0 != 0 {
                continue;
            }
            let mut reader = data::Reader::new(&src[at..]);
            let (code, at) = match row.load(&mut reader).and_then(|_| reader.finish()) {
                Ok(()) => (0, 0),
                Err(data::DecodeError::End { at }) => (1, at),
                Err(data::DecodeError::Invalid {
                    at,
                    what: "the end of the value",
                }) => (2, at),
                other => panic!("{other:?}"),
            };
            expected = (code, j as u32, reader.position() as u32, at as u32);
        }
        let mut dst = [0; 32];
        let got = gc::gc_schema_session(&order, &lengths, &src, &names, &[], 0, &mut dst, &mut []).unwrap();
        assert_eq!(
            (got.status, got.slot, got.pos, got.at),
            expected,
            "{i} {order:?} {lengths:?}"
        );
        counts[got.status as usize] += 1;
        rows.sort_by_key(|row| row.name());
        let mut saved = data::Writer::new();
        for row in &rows {
            row.save(&mut saved);
        }
        let want = if expected.0 == 0 {
            saved.as_bytes()
        } else {
            old.as_bytes()
        };
        assert_eq!(&dst[..got.written as usize], want);
        let first = (*order.iter().find(|&&id| id <= 2).unwrap() as usize - 1) * 8;
        assert_eq!(
            got.first,
            u64::from_le_bytes(want[first..first + 8].try_into().unwrap())
        );
    }
    println!("{counts:?}");
}
