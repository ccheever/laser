fn trace_result(op:u32){
    thread_local! {
        static SEEN:std::cell::Cell<u128>=std::cell::Cell::new(0);
        static TRACE:std::cell::RefCell<Option<std::fs::File>>=std::cell::RefCell::new(std::env::var("GROUP_TRACE").ok().map(|path|{
            std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap()
        }));
    }
    use std::io::Write;
    if SEEN.with(|c|{let old=c.get();c.set(old|(1u128<<op));old==c.get()}){return}
    TRACE.with(|slot|if let Some(f)=slot.borrow_mut().as_mut(){f.write_all(&[op.try_into().unwrap()]).unwrap()});
}
