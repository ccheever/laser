// Integration only. Store a set per test thread. Never use these counters
// for the benchmark or syscall replay, which run without DELIVERY_HITS.
fn observed(symbol:&'static str){
    use std::{cell::RefCell,collections::BTreeSet,io::Write};
    thread_local!{
        static HITS:RefCell<(Option<std::path::PathBuf>, BTreeSet<&'static str>)>=
            RefCell::new((std::env::var_os("DELIVERY_HITS").map(Into::into),BTreeSet::new()));
    }
    HITS.with(|slot|{
        let mut state=slot.borrow_mut();
        let (Some(dir),seen)=&mut *state else{return};
        if !seen.insert(symbol){return;}
        let thread=std::thread::current();
        let Some(name)=thread.name() else{return};
        if !name.bytes().all(|c|c.is_ascii_alphanumeric() || c==b'_' || c==b':'){return;}
        let mut out=std::fs::OpenOptions::new().append(true).create(true).open(dir.join(name)).unwrap();
        out.write_all(format!("{symbol}\n").as_bytes()).unwrap();
    });
}
