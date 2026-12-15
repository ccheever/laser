use contract_lower::dataset;
use std::env;
use std::fs;

fn main() {
    let src = fs::read_to_string(env::var("RUST_TREE").unwrap() + "/contract/lower/src/dataset.rs").unwrap();
    let tests = src.split("fn words_are_lowercase_html_data_names()").nth(1).unwrap().split("fn gesture_attr_").next().unwrap();
    let mut words: Vec<String> = tests.split(" in [").skip(1).flat_map(|row| {
        row.split(']').next().unwrap().split('"').skip(1).step_by(2).map(String::from)
    }).collect();
    assert_eq!(words.len(), 33);
    words.extend(["a","z","a0","z9","aa:","a/","a-1","a-0","a-é","{","@","a0-b2","a-z","a_","a--","0","9"].map(String::from));
    let mut seed: u32 = 1086;
    for i in 0..64 {
        let mut word = String::new();
        for _ in 0..i%15 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            word.push(b"abzc-09-A!"[(seed >> 8) as usize % 10] as char);
        }
        words.push(word);
    }
    for w in &words {
        println!("word\t{w}\t{}", dataset::is_word(w));
    }
}
