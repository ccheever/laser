use super::*;
pub fn emit() {
    use SecretError::*;
    let mut errors = vec![
        UnavailableBeforeFirstUnlock("🔒".into()),
        InvalidName("name".into()),
        Unavailable("x".into()),
        Io("io".into()),
        InvalidData("bad".into()),
        Busy,
        DurabilityUnknown("uncertain".into()),
    ];
    errors.push(check_name("..").unwrap_err());
    errors.push(check_app_name(".internal").unwrap_err());
    for (i, e) in errors.into_iter().enumerate() {
        let tag = if i < 7 { i } else { 1 };
        let m = match &e {
            UnavailableBeforeFirstUnlock(m)
            | InvalidName(m)
            | Unavailable(m)
            | Io(m)
            | InvalidData(m)
            | DurabilityUnknown(m) => m.as_str(),
            Busy => "",
        };
        let s = e.to_string();
        println!("pub fn test_sec_error_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar dst: FixedArray[u8,160]=fixed_new()");
        if i >= 7 {
            let name = if i == 7 { ".." } else { ".internal" };
            println!("\tif sec_invalid(name: {},code: {},edit dst: dst.as_mut_slice())!={}: return false",bytes(name),i-6,m.len());
            println!(
                "\tif not gr_eq(a: dst.as_slice().take({}),b: {}): return false",
                m.len(),
                bytes(m)
            );
        }
        println!("\tif sec_display(tag: {tag},message: {},edit dst: dst.as_mut_slice())!={}: return false",bytes(m),s.len());
        println!(
            "\treturn gr_eq(a: dst.as_slice().take({}),b: {})",
            s.len(),
            bytes(s)
        );
    }
}
