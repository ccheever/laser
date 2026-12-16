// Include the private function verbatim. Only its error transport is local.
type Result<T> = std::result::Result<T, String>;
include!("validate.rs");

fn main() {
    let base = "0123456789ABCDEFabcdef0123456789abcdef00";
    let mut cases = vec![String::new(), base.to_owned(), base[..39].into(), format!("{base}0")];
    let mut state = 17u32;
    for c in b"/09:@AFG`afg~\0" {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut input = base.as_bytes().to_vec();
        input[(state % 40) as usize] = *c;
        cases.push(String::from_utf8(input).unwrap());
    }
    cases.push(format!("{}é", &base[..38]));
    for input in cases {
        match validate_commit(&input) {
            Ok(key) => println!("{}\t{}\t", hex(input.as_bytes()), key),
            Err(e) => println!("{}\t\t{}", hex(input.as_bytes()), hex(e.as_bytes())),
        }
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|c| format!("{c:02x}")).collect()
}
