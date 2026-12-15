// The same lowering, verification and interpreter as laser test. Runtime
// loans avoid literal array limits. This driver contains no route logic.
use laser_pilot::{ExecOutcome, PilotState, Val};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{fs, thread};

fn main() {
    let source = fs::read_to_string("packed.lsrk").unwrap();
    let (beam, asm) = laser_syntax::compact::lower_with_asm(&source).unwrap();
    assert!(asm.is_empty());
    let mut module = laser_ir::elaborate_for_width("packed", &beam, None);
    assert!(!module.has_errors(), "{:?}", module.diagnostics);
    laser_verify::verify_module(&mut module);

    let data = fs::read("pilot.bin").unwrap();
    let mut rest = &data[..];
    let mut jobs = Vec::new();
    while !rest.is_empty() {
        let mut header = [0usize; 5];
        for n in &mut header {
            *n = u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
            rest = &rest[4..];
        }
        let [id, part, words, input, output] = header;
        assert!(words <= 1 << 23 && output > 0);
        let (src, tail) = rest.split_at(input);
        let (want, tail) = tail.split_at(output);
        rest = tail;
        jobs.push((words, id, part, src, want));
    }
    assert!(!jobs.is_empty());
    jobs.sort_by_key(|job| std::cmp::Reverse(job.0));
    let counter = AtomicUsize::new(0);
    thread::scope(|scope| {
        for _ in 0..std::env::var("PILOT_THREADS").map_or(4, |n| n.parse().unwrap()) {
            scope.spawn(|| {
                while let Some(&(words, id, part, src, want)) =
                    jobs.get(counter.fetch_add(1, Ordering::Relaxed))
                {
                    let mut args = [
                        Val::Bytes(src.to_vec()),
                        Val::Bytes(vec![0; want.len()]),
                        Val::Bytes(vec![0; words * 4]),
                    ];
                    // The quadratic validation of 200 declarations can exceed
                    // the CLI default. Give these exact inputs a larger budget.
                    let fuel = if (4933..=4935).contains(&id) {
                        100_000_000
                    } else {
                        5_000_000
                    };
                    let mut pilot = PilotState::new(&module, fuel);
                    let result = pilot.eval_fn("route_run", &mut args);
                    assert!(
                        matches!(result, ExecOutcome::Return(Val::Int(n)) if n==want.len() as i128),
                        "vector {id}/{part}: {result:?}, expected {} bytes",
                        want.len()
                    );
                    assert!(
                        matches!(&args[1],Val::Bytes(bytes) if bytes==want),
                        "wrong output for vector {id}/{part}"
                    );
                    println!("pass {id} {part}");
                }
            });
        }
    });
    println!("{} Pilot calls passed", jobs.len());
}
