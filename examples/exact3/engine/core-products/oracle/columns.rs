include!(env!("BINDINGS"));
fn main() {
    let dictionary = ["","0.875","0.875em","0.875em ","🚆","\0","ABC","b","0.875em","em"];
    let mut words = Vec::with_capacity(128);
    let mut ends = Vec::with_capacity(16);
    let mut names = Vec::with_capacity(16);
    let mut state=17u64;
    let mut count=0;
    for i in 0..1_000_000u32 {
        names.clear();
        words.clear();
        ends.clear();
        for _ in 0..=i%15 {
            state=state.wrapping_mul(6364136223846793005).wrapping_add(1);
            let s=dictionary[(state>>32) as usize % dictionary.len()];
            names.push(s);
            words.extend_from_slice(s.as_bytes());
            ends.push(words.len() as u32);
        }
        let expected=names.iter().copied().position(ORIGINAL_PREDICATE)
            .map(|x| x as u32).unwrap_or(u32::MAX);
        let actual=ffi::cp_find(&words,&ends).unwrap();
        assert_eq!(actual,expected,"case {i}: {names:?}");
        count+=1;
    }
    println!("matched {count} interned string tables");
}
