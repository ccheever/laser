// Test-only controls in the scratch bridge. Change outputs only *after*
// the real native call succeeds. No challenge is active in normal tests.
thread_local! {
    static TARGET: std::cell::Cell<(&'static str,bool)> = const {std::cell::Cell::new(("",false))};
    static SEEN: std::cell::Cell<u8> = const {std::cell::Cell::new(0)};
}
pub fn challenge(name:&'static str, discard:bool) {
    TARGET.with(|v|v.set((name,discard)));
    SEEN.with(|v|v.set(0));
    unsafe {ea_reset_bits()}
}
pub fn seen()->u8 {SEEN.with(|v|v.get())}
fn alter(name:&str)->bool {
    let yes=TARGET.with(|v|v.get().0==name);
    if yes {SEEN.with(|v|v.set(v.get()|1))}
    yes
}
pub fn discard(name:&str)->bool {
    let yes=TARGET.with(|v|v.get()==(name,true));
    if yes {SEEN.with(|v|v.set(v.get()|2))}
    yes
}
extern "C" {fn ea_reset_bits();}
