// Force each document through the same continuation as an oversized loan.
include!("grammar.rs");
fn batch(lane: usize, total: usize) -> usize {
    let mut state = 20261216u32.wrapping_add(lane as u32);
    let mut number = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state as usize
    };
    let mut checked = 0;
    for i in (lane..total).step_by(4) {
        let s = format!("{} 🐚 {i:016x}", document(i, &mut number));
        let x = number() % (s.encode_utf16().count() + 1);
        let a = (i % 3 != 0).then(|| stock::Range::caret(x as u32));
        let b = (i % 3 != 0).then(|| port::Range::caret(x as u32));
        assert_eq!(stock::wire::style(&s, a), port::wire::style(&s, b), "{i} {s:?}");
        checked += 1;
    }
    checked
}
fn main() {
    let total = 1_000_000;
    let jobs: Vec<_> = (0..4)
        .map(|lane| std::thread::spawn(move || batch(lane, total)))
        .collect();
    let checked: usize = jobs.into_iter().map(|job| job.join().unwrap()).sum();
    assert_eq!(checked, total);
    println!("matched {checked} generated paged styles");
}
