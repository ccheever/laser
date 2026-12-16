use std::cell::Cell;
struct Observed<O> { count: Cell<Option<O>> }
include!("stock.rs");

fn evaluate(outstanding: usize, unsaved: usize, unstored: usize, failed: bool) -> bool {
    struct Started { outstanding: usize }
    struct Engine { publications: usize }
    impl Engine { fn counts(&self) -> &Self { self } }
    struct Probe { started: Started, engine: Engine }
    struct End { unsaved: usize, unstored_replies: usize, store_close: Option<()> }
    impl Probe {
        fn read(&self, ended: End) -> Result<usize, String> {
            include!("read.rs")
        }
    }
    Probe { started: Started { outstanding }, engine: Engine { publications: 63 } }
        .read(End { unsaved, unstored_replies: unstored, store_close: failed.then_some(()) })
        .is_ok()
}

fn main() {
    let mut seed=3579u64;
    for i in 0..32 {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let word=if i<16 {1} else {seed as usize};
        let a=if i&1==0 {0} else {word};
        let b=if i&2==0 {0} else {word};
        let c=if i&4==0 {0} else {word};
        let fail=i&8!=0;
        let seen=Cell::new(0);
        let obs=Observed{count: Cell::new(Some(|r:Result<usize,String>| seen.set(if r.is_ok(){1}else{2})))};
        obs.observe_end(|| if evaluate(a,b,c,fail){Ok(63)}else{Err("drain".into())});
        obs.observe_end(|| panic!("second read"));
        println!("{a} {b} {c} {fail} {}",seen.get());
    }
}
