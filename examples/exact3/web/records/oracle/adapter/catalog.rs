// Appended to the generated ABI in the scratch tree. Only symbol names
// are fixed by Rust callers. Every Id field is supplied by the K archive.
fn main() {
    for (tag, sym) in [
        "STATIC",
        "REGION_FALLBACK",
        "REPEATED",
        "CREDENTIAL_ADDRESS",
        "INPUT",
        "URL_CONTINUITY",
        "IO",
        "USAGE",
    ]
    .iter()
    .enumerate()
    {
        let field = |title| {
            let mut out = [0; 256];
            let n = web_records_catalog(tag as u32, title, &mut out).unwrap();
            String::from_utf8(out[..n as usize].to_vec()).unwrap()
        };
        let mut buf = [0; 2048];
        let n = web_records_diagnostic(tag as u32, b"", b"", &mut buf).unwrap();
        let mut cells = [0; 128];
        let mut pool = [0; 2048];
        assert!(web_records_leaves(&buf[..n as usize], &mut cells, &mut pool).unwrap() > 6);
        let text = |i: usize| {
            let range = cells[i * 2 + 1];
            std::str::from_utf8(&pool[range as u32 as usize..(range >> 32) as usize]).unwrap()
        };
        let variant = |s: &str| s[..1].to_uppercase() + &s[1..];
        assert_eq!(field(false), text(0));
        println!("pub(crate) const {sym}: Id = Id {{name:{:?},title:{:?},class:Class::{},severity:Severity::{}}};",
                 text(0),field(true),variant(text(1)),variant(text(2)));
    }
}
