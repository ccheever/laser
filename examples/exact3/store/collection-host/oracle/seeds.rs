// The named cases and their expected failure text come from the Rust test.
include!(env!("SEEDS"));

fn main() {
    for s in SEEDS {
        let _ = mutate(include_str!(env!("ORIGINAL_QUEUE")), s);
        println!("{}\t{}\t{}", s.name, s.test, s.words);
    }
}
