fn record_vector(group:&str, row:&[u8]){
    use std::fmt::Write;
    let mut encoded=String::new();
    for b in row { write!(encoded,"{b:02x}").unwrap(); }
    println!("SC_VECTOR {group} {encoded}");
}
