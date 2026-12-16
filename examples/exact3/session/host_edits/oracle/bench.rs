use std::hint::black_box;
use std::mem::size_of;
use std::time::Instant;
use ses_bindings::{SesAcceptedEdit, ses_host_argument};

pub fn bench() {
    let mut rows = Vec::new();
    let mut journal = Vec::new();
    for i in 0..64 {
        let splice = SourceSplice {
            file: "app.contract".into(), start: i, was: "0.5".into(),
            written: "0.75".into(), after_sha256: "0".repeat(64),
        };
        let argument = i % 3 == 0;
        let saved = SavedSplice { splice, argument, undid: None };
        journal.push(AcceptedEdit {
            point: i+1, id: i.to_string(), source: Some(UndoEdit::Splice(saved)),
            head: Some(i), previous: i.checked_sub(1),
        });
        rows.push(SesAcceptedEdit {
            serial: i as u64, checkpoint: i as u32+1, inverse: 0,
            splice: if argument { i as u32+1 } else { 0 },
        });
    }
    println!("rows {} {}", size_of::<AcceptedEdit>()*64, size_of::<SesAcceptedEdit>()*64);
    for round in 0..13 {
        let mut times = [0; 3];
        let mut sums = [0u64; 3];
        for variant in [round%3, (round+1)%3, (round+2)%3] {
            let then = Instant::now();
            for i in 0..100000 {
                let index = black_box(i%80);
                let key = if variant == 1 {
                    ses_host_argument(black_box(&rows), 64, index as u32).unwrap()
                } else {
                    argument_splice(black_box(&journal), index).map_or(0, |s| s.start as u32+1)
                };
                sums[variant] += black_box(key as u64);
            }
            times[variant] = then.elapsed().as_nanos();
        }
        assert!(sums[0] > 0 && sums[0] == sums[1] && sums[0] == sums[2]);
        if round > 1 { println!("pair {} {} {} {}", times[0], times[1], times[2], sums[0]); }
    }
}
