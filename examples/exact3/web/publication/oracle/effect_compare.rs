use std::path::{Path,PathBuf};
use std::time::{Instant,Duration};
mod publication {
    include!(env!("BINDINGS"));
}
include!("adapter/effects.rs");

fn main() {
    let tmp=std::env::temp_dir();
    assert_eq!(publication_resolve(&tmp).unwrap(),tmp.canonicalize().unwrap());
    let absent=tmp.join(format!("absent-clock-{}",std::process::id()));
    assert_eq!(publication_resolve(&absent).unwrap_err().kind(),absent.canonicalize().unwrap_err().kind());
    let mark=publication_start();
    let _elapsed=publication_end(mark);
    let mut count=0;
    let mut seed=9880889u64;
    for i in 0..1_000_000 {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let value=Duration::new(seed,((seed>>9)%1_000_000_000) as u32);
        let mut s=publication::web_publication_effects(i+1).unwrap();
        let q=publication::web_publication_request(&mut s,1,0).unwrap();
        assert!(publication::web_publication_accept(&mut s,&effect_reply(q,0,1,0,5)).unwrap());
        let q=publication::web_publication_request(&mut s,2,5).unwrap();
        let done=effect_reply(q,0,value.subsec_nanos(),value.as_secs(),0);
        assert!(publication::web_publication_accept(&mut s,&done).unwrap());
        assert_eq!(s.millis,value.as_millis() as u64,"case {i} {value:?}");
        count+=1;
    }
    println!("{count}");
}
