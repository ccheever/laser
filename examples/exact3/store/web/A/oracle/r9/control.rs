// The probe changes a successful K reply, never the input to the
// unmodified Rust function. Only the audit build links these hooks.
thread_local! {
    static TARGET: std::cell::Cell<&'static str> = const { std::cell::Cell::new("") };
    static SEEN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
fn change(name: &str) -> bool {
    if name != TARGET.get() { return false; }
    SEEN.set(SEEN.get()+1);
    true
}

pub fn verify(id:usize, adapter:fn(usize)->String) {
    let (entry,symbol)=ENTRIES[id];
    let expected=reference(id);
    assert_eq!(adapter(id),expected,"oracle mismatch at {entry}");
    SEEN.set(0);
    TARGET.set(symbol);
    let observed=adapter(id);
    TARGET.set("");
    assert!(SEEN.get()>0,"{entry} skipped {symbol}");
    if observed==expected {
        println!("ignored {entry} {symbol}");
        std::process::exit(19);
    }
    println!("confirmed {entry} {symbol}");
}
