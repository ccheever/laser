// Measure the engine queue boundary with one word per opaque payload.
// Exclude allocation from both timed loops. Warm both paths before sampling.
use std::{collections::VecDeque, hint::black_box, time::Instant};

mod k {
    include!(env!("CE_BINDINGS"));
}

fn main() {
    let mut events = Vec::new();
    for line in include_str!("cases.jsonl").lines() {
        if let Some(rest) = line.strip_prefix("[\"queue\",") {
            let mut row = rest
                .trim_end_matches(']')
                .split(',')
                .map(|v| v.parse::<u32>().unwrap());
            events.push((
                row.next().unwrap(),
                row.next().unwrap(),
                row.next().unwrap(),
            ));
        }
    }
    let mut rust = VecDeque::<u32>::with_capacity(16);
    let mut cursor = [0; 2];
    let mut slots = [0; 16];
    let mut measure = |laser: bool| {
        let mut sum = 0u64;
        let start = Instant::now();
        for _ in 0..10_000 {
            for &(op, id, status) in black_box(&events) {
                let actual = if laser {
                    let slot = match op {
                        0 => k::ce_queue_push(&mut cursor).unwrap(),
                        1 => k::ce_queue_pop(&mut cursor).unwrap(),
                        _ => k::ce_queue_at(&cursor, status).unwrap(),
                    };
                    match slot.checked_sub(1) {
                        Some(i) if op == 0 => {
                            slots[i as usize] = id;
                            id
                        }
                        Some(i) => slots[i as usize],
                        None => 0,
                    }
                } else {
                    match op {
                        0 if rust.len() == 16 => 0,
                        0 => {
                            rust.push_back(id);
                            id
                        }
                        1 => rust.pop_front().unwrap_or_default(),
                        _ => rust[status as usize],
                    }
                };
                assert_eq!(actual, if op == 0 && status == 4 { 0 } else { id });
                sum += u64::from(actual);
            }
            if laser {
                while k::ce_queue_pop(&mut cursor).unwrap() != 0 {}
            } else {
                while rust.pop_front().is_some() {}
            }
        }
        (start.elapsed().as_nanos(), sum)
    };
    assert_eq!(measure(false).1, measure(true).1);
    println!("pair\trust_ns\tk_ns\tchecksum");
    for i in 1..=9 {
        let a = measure(i % 2 == 0);
        let b = measure(i % 2 != 0);
        let (r, k) = if i % 2 == 0 { (b, a) } else { (a, b) };
        assert_eq!(r.1, k.1);
        println!("{i}\t{}\t{}\t{}", r.0, k.0, r.1);
    }
}
