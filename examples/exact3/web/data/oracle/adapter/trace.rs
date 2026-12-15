
#[cfg(test)]
fn data_trace(operation:&str){
    use std::io::Write;
    let Some(path)=std::env::var_os("WEB_DATA_TRACE") else {return};
    if let Some(case)=std::thread::current().name() {
        if case.starts_with("app_data::tests::publication::") {
            let mut out=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
            writeln!(out,"{case} {operation}").unwrap();
        }
    }
}
