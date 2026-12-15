mod bindings {
    include!(env!("BINDINGS"));
}
use bindings::ffi as k;
use std::{hint::black_box, time::Instant};
fn main() {
    let mut seed = 1172u64;
    let mut jobs = Vec::new();
    for i in 0..24 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut h = state(seed);
        h.selected = true;
        h.text = true;
        if i % 2 != 0 {
            h.ordinary = false;
            h.text_rows = true;
            h.other_rows = false;
            h.managed_textarea = false;
            h.editable = false;
            h.change = false;
            h.text_node = (i % 3 == 0).then_some(i);
        }
        jobs.push(h);
    }
    let emit = |idx: usize, h: &Hooks, use_k: bool| {
        let adopt = idx % 4 >= 2;
        if use_k {
            let mask = h.control_mask();
            if idx % 2 == 0 {
                written(|d| k::web_control_ordinary(mask, d))
            } else {
                written(|d| k::web_control_text(mask, adopt as u8, d))
            }
        } else if idx % 2 == 0 {
            h.ordinary_activation().unwrap()
        } else {
            h.text_activation(adopt).unwrap()
        }
    };
    let mut rust_capacity = 0;
    let mut k_capacity = 0;
    let answers = jobs
        .iter()
        .enumerate()
        .map(|(i, h)| {
            let a = emit(i, h, false);
            let b = emit(i, h, true);
            assert_eq!(a, b);
            rust_capacity += a.capacity();
            k_capacity += b.capacity();
            a
        })
        .collect::<Vec<_>>();
    let run = |kind: usize| {
        let start = Instant::now();
        for _ in 0..24 {
            for (i, h) in black_box(&jobs).iter().enumerate() {
                let script = emit(i, h, kind == 1);
                assert_eq!(black_box(&script), &answers[i]);
            }
        }
        start.elapsed().as_nanos()
    };
    eprintln!(
        "calls={} inputs_bytes={} result_bytes={} rust_return_capacity={} k_return_capacity={}",
        jobs.len() * 24,
        std::mem::size_of_val(jobs.as_slice()),
        answers.iter().map(String::len).sum::<usize>(),
        rust_capacity,
        k_capacity
    );
    for i in 0..24 {
        let mut times = [0; 3];
        let order = [
            [0, 1, 2],
            [1, 2, 0],
            [2, 0, 1],
            [0, 2, 1],
            [1, 0, 2],
            [2, 1, 0],
        ];
        for k in order[i % 6] {
            times[k] = run(k);
        }
        if i >= 3 {
            println!("{} {} {}", times[0], times[1], times[2]);
        }
    }
}
