pub(super) fn trace(op:u64,words:&[u64]) {
    use std::io::Write;
    let mut row=vec![op];
    row.extend(words);
    thread_local! {static SEEN:std::cell::RefCell<std::collections::HashSet<Vec<u64>>>=Default::default();}
    if SEEN.with(|s|s.borrow_mut().insert(row.clone())) {
        let mut f=std::fs::OpenOptions::new().append(true).open(std::env::var("OBS_ROWS").unwrap()).unwrap();
        f.write_all(format!("{}\n",row.iter().map(|x|x.to_string()).collect::<Vec<_>>().join(" ")).as_bytes()).unwrap();
    }
}
