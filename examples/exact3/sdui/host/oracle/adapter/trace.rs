// Trace distinct successful calls once per test thread. Keep this outside
// the generated library and outside the production K sources.
fn observed(symbol:&'static str) {
    use std::io::Write;
    thread_local!{
        static SEEN:std::cell::RefCell<std::collections::BTreeSet<&'static str>>=Default::default();
    }
    if !SEEN.with(|s|s.borrow_mut().insert(symbol)){return;}
    if let Ok(path)=std::env::var("SH_TRACE"){
        let mut out=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
        let line=format!("{}\t{}\n",std::thread::current().name().unwrap_or("unnamed"),symbol);
        out.write_all(line.as_bytes()).unwrap();
    }
    if std::env::var("SH_REFUSE").ok().as_deref()==Some(symbol) {panic!("negative control refused {symbol}")}
}
