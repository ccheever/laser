use vocab_k::ffi;

fn copied(f: impl Fn(&mut [u8]) -> Result<i64, ffi::LaserError>) -> String {
    let mut dst = vec![0; 2048];
    loop {
        let n = f(&mut dst).unwrap();
        if n == -1 {
            assert!(dst.len() < u32::MAX as usize);
            dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize), 0);
            continue;
        }
        dst.truncate(n.try_into().unwrap());
        return String::from_utf8(dst).unwrap();
    }
}
fn decode(data: &str) -> Vec<Function> {
    let mut fields = data.split_terminator('\0');
    let mut result = Vec::new();
    while let Some(name) = fields.next() {
        let sig = fields.next().unwrap();
        let mut rows = Vec::new();
        loop {
            let call = fields.next().unwrap();
            if call.is_empty() {
                break;
            }
            rows.push(Row {
                call: call.into(),
                rule: fields.next().unwrap().into(),
                example: fields.next().unwrap().into(),
            });
        }
        result.push(Function {
            name: name.into(),
            signature: (!sig.is_empty()).then(|| sig.into()),
            rows,
        });
    }
    result
}
/// The K signature writer.
pub fn signature(f: Stdlib) -> String {
    copied(|dst| ffi::cli_signature(f.name().as_bytes(), dst))
}
/// All rows in K order.
pub fn functions() -> Vec<Function> {
    decode(&copied(ffi::cli_functions))
}
/// K selects the row before transport.
pub fn function(name: &str) -> Option<Function> {
    decode(&copied(|dst| ffi::cli_function(name.as_bytes(), dst))).pop()
}
#[cfg(test)]
fn names(call: &str) -> Vec<String> {
    copied(|dst| ffi::cli_vocab_names(call.as_bytes(), dst))
        .split_terminator('\0')
        .map(String::from)
        .collect()
}
