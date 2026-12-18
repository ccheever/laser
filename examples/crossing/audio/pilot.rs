//! @ref LLP 0049.016#decision-before-measurement — exercise the portable
//! semantics on histories that outlive their input. No additions to K source.
use laser_pilot::{ExecOutcome, PilotState, Val};

fn u(n: u32) -> Val {
    Val::Int(n.into())
}

fn main() {
    for file in std::env::args().skip(1) {
        let source = std::fs::read_to_string(&file).unwrap();
        let (beam, _, _) = laser_syntax::compact::lower_selection_mapped(&source).unwrap();
        let ir = laser_ir::elaborate_k("history", &beam, &[], None).0;
        assert!(!ir.has_errors(), "{:?}", ir.diagnostics);
        let run = |name: &str, args: &mut [Val], expect: u64| {
            let got = PilotState::new(&ir, 1_000_000).eval_fn(name, args);
            assert_eq!(
                got,
                ExecOutcome::Return(Val::Int(expect.into())),
                "{name} in {file}"
            );
        };
        let mut reads = 0;
        for c in [32u32, 96, 512] {
            let mut h = Val::Slice(vec![u(0x55aaaa55); c as usize]);
            run("clear", std::slice::from_mut(&mut h), 0);
            let mut logical = vec![0u32; c as usize];
            let mut p = 0;
            for (n, limit) in [(32, 1), (c, 16777216), (c - 32, 7), (32, 0), (c, 1111)] {
                if n == 0 {
                    continue;
                }
                let mut src = Vec::new();
                for i in 0..n {
                    let x = match i % 6 {
                        0 => i32::MIN,
                        1 => i32::MAX,
                        2 => -limit,
                        3 => limit,
                        4 => -1,
                        _ => i as i32 - 15,
                    };
                    src.push(u(x as u32));
                    logical.push(x.clamp(-limit, limit) as u32);
                }
                let mut call = [Val::Slice(src), h, u(p), u(limit as u32)];
                let copy = call[0].clone();
                p = (p + n) % c;
                run("push", &mut call, p.into());
                assert_eq!(call[0], copy);
                let [_, returned, _, _] = call;
                h = returned;
                for age in 0..c {
                    let sample = logical[logical.len() - 1 - age as usize];
                    run("peek", &mut [h.clone(), u(p), u(age)], sample.into());
                    reads += 1;
                }
                let mut bad = [Val::Slice(vec![u(42); 32]), h.clone(), u(p), u(16777217)];
                run("push", &mut bad, u32::MAX.into());
                assert_eq!(bad[1], h);
                run("peek", &mut [h.clone(), u(p), u(c)], u64::MAX);
            }
        }
        println!("{file}: {reads} Pilot sample reads");
    }
}
