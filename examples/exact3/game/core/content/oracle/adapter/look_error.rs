pub(crate) mod no {
    use crate::{content_k as k, data::refusal::Fragment};
    fn error(
        code: u32,
        first: &'static str,
        second: &str,
        other: Option<&'static str>,
        a: u64,
        b: u64,
    ) -> Fragment {
        let mut text = vec![0; 256 + first.len() * 3 + second.len()];
        let mut storage = vec![0; text.len() + 32 + first.len() + second.len()];
        let packed = k::gc_content_look_error(
            code,
            first.as_bytes(),
            second.as_bytes(),
            a,
            b,
            &mut text,
            &mut storage,
        )
        .unwrap();
        assert_ne!(packed, 0);
        let at = (packed >> 32) as usize;
        text.truncate(at);
        let wire = &storage[at..][..packed as u32 as usize];
        let label = match &wire[..5] {
            b"E0751" => "E0751",
            b"E0752" => "E0752",
            b"E0753" => "E0753",
            b"E0754" => "E0754",
            _ => unreachable!(),
        };
        let mut input = &wire[5..];
        let mut args = Vec::new();
        while !input.is_empty() {
            match input[0] {
                1 => {
                    args.push(u64::from_le_bytes(input[1..9].try_into().unwrap()).into());
                    input = &input[9..];
                }
                3 => {
                    let len = u32::from_le_bytes(input[1..5].try_into().unwrap()) as usize;
                    let arg = std::str::from_utf8(&input[5..5 + len]).unwrap();
                    if args.is_empty() {
                        assert_eq!(arg, first);
                        args.push(first.into());
                    } else if let Some(name) = other {
                        assert_eq!(arg, name);
                        args.push(name.into());
                    } else {
                        args.push(arg.to_owned().into());
                    }
                    input = &input[5 + len..];
                }
                _ => unreachable!(),
            }
        }
        Fragment::new(String::from_utf8(text).unwrap(), label, args)
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn missing(row: &'static str, key: &str) -> Fragment {
        error(751, row, key, None, 0, 0)
    }
    pub fn look_part(row: u64, key: u64) -> Fragment {
        error(753, "", "", None, row, key)
    }
    pub fn description(found: u64, expected: u64) -> Fragment {
        error(752, "", "", None, found, expected)
    }
    pub fn look_type(first: &'static str, second: &'static str) -> Fragment {
        error(754, first, second, Some(second), 0, 0)
    }
}
