use exact_apple_auth::{answer, SheetEnd};
use exact_auth_oauth::AuthError;

#[path = "inputs/records.rs"]
mod records;
#[path = "inputs/sheet.rs"]
mod sheet;
#[path = "inputs/security.rs"]
mod security;
#[path = "../tests/support/mod.rs"]
mod support;
fn main() {
    sheet::pages();
    records::keys();
    security::traces();
    let sheet = include_str!("../tests/sheet.rs");
    for (i, line) in sheet
        .lines()
        .filter(|s| {
            s.trim_start().starts_with("answer(SheetEnd::")
                || s.contains("assert_eq!(answer(SheetEnd::")
        })
        .enumerate()
    {
        let fields = line.split_once("SheetEnd::").unwrap().1;
        let (variant, tail) = fields.split_once(", ").unwrap();
        let input = tail.split('"').nth(1).unwrap();
        let end = match variant {
            "Callback" => SheetEnd::Callback,
            "Cancelled" => SheetEnd::Cancelled,
            "Failed" => SheetEnd::Failed,
            _ => panic!(),
        };
        let (code, expected) = match answer(end, input) {
            Ok(s) => (s.len() as i64, s),
            Err(AuthError::AccessDenied) => (-1, String::new()),
            Err(AuthError::AuthorizationRefused) => (-2, String::new()),
            _ => panic!(),
        };
        println!("pub fn test_aa_answer_{i}() -> bool:\n\tvar dst: FixedArray[u8, 64]=fixed_new()\n\tlet n=aa_answer(ending: {}, callback: b{input:?}, edit dst: dst.as_mut_slice())\n\treturn n=={code} and dst.as_slice().eq_at(0, b{expected:?}) and dst[{}]==0",end as u32,expected.len());
    }
}
