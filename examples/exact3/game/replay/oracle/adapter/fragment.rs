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
    use grbindings::ffi::gr_receipt;
    let mut numbers = [0; 3];
    let mut strings: [String; 3] = Default::default();
    let mut wire: [Vec<u8>; 3] = Default::default();
    for (i, slot) in fields.iter().enumerate() {
        match slot {
            Slot::Number(n) => numbers[i] = *n,
            Slot::Static(s) => strings[i] = s.to_string(),
            Slot::Owned(s) => strings[i] = s.clone(),
            Slot::Nested(inner) => {
                #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
                {
                    strings[i] = inner.to_string();
                }
                inner
                    .data
                    .write(|b| {
                        wire[i].extend(b);
                        Ok::<_, ()>(())
                    })
                    .unwrap();
                continue;
            }
        }
        wire[i].extend(strings[i].as_bytes());
    }
    let [a, b, c] = numbers;
    let write = |out: &mut [u8]| {
        gr_receipt(out, name.as_bytes(), a, b, c, &wire[0], &wire[1], &wire[2]).unwrap()
    };
    let mut bytes = vec![0; write(&mut []).size as usize];
    let declaration = write(&mut bytes);
    let mut tags = declaration.args;
    let offsets = [
        declaration.first,
        declaration.second,
        declaration.third,
        declaration.size,
    ];
    let mut args = Vec::with_capacity(fields.len());
    for (i, slot) in fields.into_iter().enumerate() {
        let arg = &bytes[offsets[i] as usize..offsets[i + 1] as usize];
        args.push(match (tags & 15, arg[0], slot) {
            (1, 1, _) => Argument::Unsigned(u64::from_le_bytes(arg[1..].try_into().unwrap())),
            (2, 3, Slot::Static(t)) if t.as_bytes() == &arg[5..] => Argument::Text(t),
            (3, 3, _) => Argument::Owned(String::from_utf8(arg[5..].to_vec()).unwrap()),
            (4, 5, Slot::Nested(inner)) if arg[1..] == wire[i][1..] => {
                Argument::Nested(Box::new(inner.data))
            }
            _ => unreachable!("K and Rust refusal signatures differ"),
        });
        tags >>= 4;
    }
    assert_eq!(tags, 0);
    let code = code_literal(declaration.code);
    assert_eq!(&bytes[1..6], code.as_bytes());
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
