// Test instrumentation only, outside the adapter.
fn record_fixture(words:&[u32],root:u32,dimension:bool,text:&str,js:&str) {
    use std::io::Write;
    let mut log=std::fs::OpenOptions::new().create(true).append(true)
        .open(std::env::var_os("WEB_FINITE_ROWS").unwrap()).unwrap();
    serde_json::to_writer(&mut log,&(words,root,dimension,text,js)).unwrap();
    log.write_all(b"\n").unwrap();
}
