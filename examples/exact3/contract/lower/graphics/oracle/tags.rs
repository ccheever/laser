// These predicates are private. The driver prepends their original source.
#[cfg(bench)]
include!("abi/graphics.rs");

fn main() {
    let words: Vec<_> = include_str!("words").lines().collect();
    #[cfg(not(bench))]
    for tag in &words {
        println!(
            "{tag}\t{}\t{}\t{}\t{}",
            is_element(tag),
            in_svg(true, Some(tag)),
            in_svg(false, Some(tag)),
            is_length_prop(tag)
        );
    }
    #[cfg(bench)]
    {
        use std::{hint::black_box, time::Instant};
        for round in 0..6 {
            let mut times = [0; 2];
            let mut sums = [0; 2];
            for arm in [round % 2, 1 - round % 2] {
                let start = Instant::now();
                for _ in 0..100 {
                    for word in &words {
                        let w = black_box(*word);
                        sums[arm] += if arm == 0 {
                            is_element(w)
                        } else {
                            cl_svg_is_element(w.as_bytes()).unwrap()
                        } as usize;
                    }
                }
                times[arm] = start.elapsed().as_nanos();
            }
            assert_eq!(sums[0], sums[1]);
            println!("{} {} {}", times[0], times[1], sums[0]);
        }
    }
}
