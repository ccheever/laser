use exact_core_plan::{THEME, theme_fixed_literal};
use exact_plan::builder::PlanBuilder;
use std::{hint::black_box, time::Instant};
include!(concat!(env!("CP_ABI"), "/styles.rs"));

fn main() {
    let mut builder = PlanBuilder::new(1, 1);
    let value = "light-dark(#111111, #abcdef)";
    builder.theme_entry("none", "", value);
    let mut p = builder.finish().unwrap();
    let mut pool = format!("none{value}");
    let mut rows = [0, 4, 4, pool.len() as u32, 0, 0, 0, 0];
    let which = std::env::args().nth(1).unwrap();
    if which != "compare" {
        let mut sum = 0;
        let start = Instant::now();
        for i in 0..250000 {
            let key = black_box(if i % 3 == 0 { "miss" } else { "none" });
            let matched = if which == "k" {
                ffi::cp_colour(black_box(pool.as_bytes()), black_box(&rows), key.as_bytes()).unwrap()
                    != u32::MAX as u64
            } else {
                (THEME.colour)(black_box(&p), key).is_some()
            };
            sum += black_box(matched) as usize;
        }
        println!("{} {sum}", start.elapsed().as_nanos());
        return;
    }

    let index = p.strings.iter().position(|s| s == value).unwrap();
    let mut seed = 0x1312905au32;
    let mut hits = 0;
    let mut cases = 0;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut word = match i % 5 {
            0 => format!("#{seed:08X}"),
            1 => format!("light-dark(\u{2002}#{:06x},\n#abcdef )", seed & 0xffffff),
            2 => format!("light-dark(#{seed:08x}, #{:06x})", seed >> 8),
            3 => format!("#{:06x}", seed >> 8),
            _ => String::new(),
        };
        if seed & 8 != 0 && word.is_ascii() && !word.is_empty() {
            word.replace_range(i % word.len()..=i % word.len(), &char::from((seed >> 24) as u8).to_string());
        }
        pool.truncate(4);
        pool.push_str(&word);
        p.strings.set(index, word.as_str());
        rows[3] = pool.len() as u32;
        let answer = (THEME.colour)(&p, "none");
        assert_eq!(answer, theme_fixed_literal(&p, "none"));
        let expected = answer.map_or(u32::MAX as u64, |s| ((4 + s.len() as u64) << 32) | 4);
        assert_eq!(ffi::cp_colour(pool.as_bytes(), &rows, b"none").unwrap(), expected, "{i} {word:?}");
        cases += 1;
        hits += answer.is_some() as usize;
    }
    let more=original::random(0x2f901d3c);
    println!("{cases} {hits} {more}");
}
