// Test-only fault at the return from the generated binding. A challenge
// never interrupts a capacity retry and never changes the K input.
fn challenge(name: &str, bytes: &mut [u8], result: &mut i64) {
    if *result == -1 || *result == -2 { return; }
    if std::env::var("SCHEMA_CHALLENGE").as_deref()!=Ok(name) { return; }
    let n=if *result>=0 {*result} else {-3-*result} as usize;
    if name.ends_with("_from_toml") {
        // A successful, well-formed alternative schema, so even a caller
        // that checks success then discards the payload is observable.
        if *result<0 { return; }
        let key=b"\"package_id\":\"";
        let Some(i)=bytes[..n].windows(key.len()).position(|w|w==key) else {return};
        let Some(c)=bytes[i+key.len()..n].iter_mut().take_while(|c|**c!=b'"').find(|c|c.is_ascii_alphabetic()) else {return};
        *c=if *c==b'z' {b'y'} else {b'z'};
    } else if n==0 || matches!(name,"child"|"release_check"|"host_support_table_evaluate_declared_support") {
        bytes[0]=b'!';
        // Unit results communicate success through status alone.
        *result=if *result>=0 {-4} else {1};
    } else {
        let replacement:&[u8]=match &bytes[..n] {
            b"0"=>b"1", b"1"=>b"0", b"true"=>b"false", b"false"=>b"true",
            b"!"=>b"?", _=>b"!",
        };
        if replacement.len()>bytes.len() {return;}
        bytes[..replacement.len()].copy_from_slice(replacement);
        let size=replacement.len() as i64;
        *result=if *result>=0 {size} else {-3-size};
    }
    std::fs::write(std::env::var_os("SCHEMA_CHANGED").unwrap(),name).unwrap();
}
