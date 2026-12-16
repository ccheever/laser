
// Only the private test overlay records calls. Group by test so concurrent
// suites can interleave, keeping each warning list in emission order.
fn wc_observe(op:u32, errors:&[crate::LowerError]){
    use std::io::Write;
    let Ok(path)=std::env::var("WC_RESULTS") else{return};
    let thread=std::thread::current();
    let name=thread.name().unwrap_or("");
    if name.contains("wc_reach::"){return;}
    let mut f=std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap();
    f.write_all(format!("{name}\t{op}\t{errors:?}\n").as_bytes()).unwrap();
}
