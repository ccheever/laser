fn observe(op: &str, flags: &[u32], args: &[&str], result: &Checked<String>) {
    use std::io::Write;
    if let Ok(path)=std::env::var("MUTATION_TRACE") {
        let case=std::thread::current();
        let row=serde_json::to_vec(&(case.name(),op,flags,args,result)).unwrap();
        let mut line=row;
        line.push(b'\n');
        std::fs::OpenOptions::new().append(true).open(path).unwrap().write_all(&line).unwrap();
    }
}
