let got=(|| { BODY })();
let reason=["","commit","rollback","removal","revalidation","turn","layout","batch of writes"]
    .iter().position(|s|*s==got.unwrap_or("")).unwrap();
thread_local! {static SEEN:std::cell::RefCell<[bool;256]>=const {std::cell::RefCell::new([false;256])};}
SEEN.with(|seen| {
    if !std::mem::replace(&mut seen.borrow_mut()[flags as usize],true) {
        use std::io::Write;
        let mut file=std::fs::OpenOptions::new().append(true).open(std::env::var("OBS_TRACE").unwrap()).unwrap();
        file.write_all(format!("{}\t{flags} {reason}\n",std::thread::current().name().unwrap_or("-")).as_bytes()).unwrap();
    }
});
got
