
// Test-only instrumentation appended to the generated Rust binding.
thread_local! {
    static WATCH: std::cell::Cell<(&'static str,bool)> = const { std::cell::Cell::new(("",false)) };
}
pub fn watch(name:&'static str) {
    WATCH.set((name,false));
}
fn record(name:&str) {
    let (wanted,_)=WATCH.get();
    if name==wanted { WATCH.set((wanted,true)); }
}
pub fn observed()->bool {
    WATCH.replace(("",false)).1
}
