// Re-link the unchanged native binding with each mutated object.
// The stock differential has verified every packet in "matched".
mod k {
    include!(concat!(env!("TMPDIR"), "/full/admit.rs"));
}

fn main() {
    let cases = std::fs::read("cases").unwrap();
    let matched = std::fs::read("matched").unwrap();
    let mut at = 0;
    let mut count = 0;
    for s in cases.split(|x| *x == 255) {
        let mut t = vec![0xdeadbeef; s.len() * 18 + 36];
        let mut buf = vec![0xfe; s.len()];
        for o in 0..2 {
            for g in 0..8 {
                for run in [k::ja_admit_source, k::ja_admit_and_rewrite_traps] {
                    let len = u32::from_le_bytes(matched[at..at + 4].try_into().unwrap());
                    at += 4;
                    let end = at + len as usize;
                    let mut dst = vec![0xcd; len as usize];
                    if run(s, o, g, &mut t, &mut buf, &mut dst) != Ok(len)
                        || dst != matched[at..end]
                    {
                        println!("mismatch native {count}");
                        std::process::exit(7);
                    }
                    count += 1;
                    at = end;
                }
            }
        }
    }
    assert_eq!(at, matched.len());
    println!("{count} native mutation controls matched");
}
