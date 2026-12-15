// Time the complete raw, sorted-key document on both sides. Equal input,
// parsing, digest domain and hash are required. Keep timings observational.
mod digest;
include!(env!("SCHEMA_BINDINGS"));
use std::{hint::black_box, time::Instant};

fn main() {
    for count in [200, 1000, 4000, 10000] {
        let mut obj = serde_json::Map::new();
        for i in 0..count {
            obj.insert(format!("item{i:05}"), i.into());
        }
        let data = serde_json::to_vec(&obj).unwrap();
        let mut times = [0; 2];
        let mut answers = [0u64; 2];
        for which in 0..2 {
            let now = Instant::now();
            let input = black_box(&data);
            answers[which] = if which == 0 {
                digest::digest(serde_json::from_slice(input).unwrap())
            } else {
                let mut out = [0];
                let n = input.len() + 64;
                assert_eq!(
                    ffi::plan_schema_digest(
                        input,
                        0,
                        0,
                        &mut vec![0; n],
                        &mut vec![0; n],
                        &mut vec![0; n],
                        &mut out
                    )
                    .unwrap(),
                    0
                );
                out[0]
            };
            times[which] = now.elapsed().as_nanos();
        }
        assert_eq!(answers[0], answers[1], "{count} keys");
        println!("{count},{},{},{}", data.len(), times[0], times[1]);
    }
}
