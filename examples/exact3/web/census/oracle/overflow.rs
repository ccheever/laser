// The adapter executes the host's overflowing operation only when K
// signals that checked arithmetic would fail. Compare the state too.
include!(env!("BINDINGS"));
#[derive(Default)]
struct Counters {
    url_bytes:std::cell::Cell<usize>,
    url_writes:std::cell::Cell<usize>,
    max_single_write_bytes:std::cell::Cell<usize>,
}
mod k { pub use super::web_census_work; }
include!(env!("WORK_METHODS"));
fn main() {
    let mut tests=0;
    let mut panics=0;
    for (n,writes) in [(0,0),(usize::MAX-1,usize::MAX-1),(usize::MAX,0),(1,usize::MAX)] {
        let check=|method:fn(&Counters,&str)| {
            let c=Counters{url_bytes:n.into(),url_writes:writes.into(),..Default::default()};
            let failed=std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| method(&c,"a"))).is_err();
            (failed,c.url_bytes.get(),c.url_writes.get(),c.max_single_write_bytes.get())
        };
        let expected=check(Counters::record_url_write);
        assert_eq!(check(Counters::adapter),expected);
        panics+=usize::from(expected.0);
        tests+=1;
    }
    println!("{tests} {panics}");
}
