// Only the differential probe binary gets CL_EXPECT. Stock and dependent
// suites do not consult the reference or any recorded result.
pub fn expected(op: u32, packet: &[u8]) -> Option<&'static [u8]> {
    use std::{collections::HashMap, sync::OnceLock};
    type Cases = HashMap<u32, HashMap<Vec<u8>, Vec<u8>>>;
    static TABLE: OnceLock<Cases> = OnceLock::new();
    fn parse(s: &str) -> Vec<u8> {
        s.as_bytes()
            .chunks_exact(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect()
    }
    TABLE
        .get_or_init(|| {
            let mut table = Cases::new();
            if let Ok(path) = std::env::var("CL_EXPECT") {
                let only = omitted();
                for line in std::fs::read_to_string(path).unwrap().lines() {
                    let mut fields = line.split('\t');
                    let code = fields.next().unwrap().parse().unwrap();
                    if only.is_some_and(|id| id != code) {
                        continue;
                    }
                    let input = fields.next().unwrap();
                    let answer = fields.next().unwrap();
                    let old = table
                        .entry(code)
                        .or_default()
                        .insert(parse(input), parse(answer));
                    assert!(old.is_none());
                }
            }
            table
        })
        .get(&op)?
        .get(packet)
        .map(Vec::as_slice)
}
fn omitted() -> Option<u32> {
    std::env::var("CL_OMIT_OP").ok().map(|s| s.parse().unwrap())
}
fn controls_trace(op: u32) -> bool {
    if omitted() == Some(op) {
        return true;
    }
    if let Ok(path) = std::env::var("CL_TRACE") {
        use std::io::Write;
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap()
            .write_all(&[u8::try_from(op).unwrap()])
            .unwrap();
    }
    false
}
