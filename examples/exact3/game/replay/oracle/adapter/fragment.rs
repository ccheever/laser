enum Slot {
    Number(u64),
    Static(&'static str),
    Owned(String),
    Nested(Fragment),
}
macro_rules! numeric {
    ($($t:ty),*) => {$(
        impl From<$t> for Slot {
            fn from(n:$t) -> Slot { Slot::Number(n as u64) }
        }
    )*};
}
numeric!(u8, u16, u32, u64, usize);
impl From<&'static str> for Slot {
    fn from(s: &'static str) -> Slot {
        Slot::Static(s)
    }
}
impl From<String> for Slot {
    fn from(s: String) -> Slot {
        Slot::Owned(s)
    }
}
impl From<Fragment> for Slot {
    fn from(s: Fragment) -> Slot {
        Slot::Nested(s)
    }
}
fn fragment(name: &str, fields: Vec<Slot>) -> Error {
    use exact_game_data::refusal::Argument;
    let declaration = grbindings::ffi::gr_declaration(name.as_bytes()).unwrap();
    let mut tags = declaration.args;
    let mut numbers = [0; 3];
    let mut strings = [String::new(), String::new(), String::new()];
    let mut args = Vec::with_capacity(fields.len());
    for (i, slot) in fields.into_iter().enumerate() {
        args.push(match (tags & 15, slot) {
            (1, Slot::Number(value)) => {
                numbers[i] = value;
                Argument::Unsigned(value)
            }
            (2, Slot::Static(s)) => {
                strings[i] = s.into();
                Argument::Text(s)
            }
            (3, Slot::Owned(s)) => {
                strings[i] = s.clone();
                Argument::Owned(s)
            }
            (4, Slot::Nested(inner)) => {
                #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
                {
                    strings[i] = inner.to_string();
                }
                Argument::Nested(Box::new(inner.data))
            }
            _ => unreachable!("K and Rust refusal signatures differ"),
        });
        tags >>= 4;
    }
    assert_eq!(tags, 0);
    let code = code_literal(declaration.code);
    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
    {
        let [a, b, c] = numbers;
        let [x, y, z] = strings;
        let mut output = vec![0; 512 + x.len() + y.len() + z.len()];
        let n = grbindings::ffi::gr_refusal(
            &mut output,
            declaration.code,
            a,
            b,
            c,
            x.as_bytes(),
            y.as_bytes(),
            z.as_bytes(),
        )
        .unwrap();
        assert!(n as usize <= output.len());
        output.truncate(n as usize);
        Error(Fragment::new(
            String::from_utf8(output).unwrap(),
            code,
            args,
        ))
    }
    #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
    {
        Error(Fragment::delivery(code, args))
    }
}
