pub(crate) fn border_part(name: &str, text: &str, span: Span, slot: u32) -> Result<Expr, crate::LowerError> {
    use exact_kernel_style::{
        StyleId, StyleProps, StyleValue,
        style::{scale, theme},
    };
    let mut dst = vec![0; text.len() * 3 + name.len() * 2 + 512];
    let mut offsets = vec![0; text.len() + 2];
    let mut replies = vec![0; text.len() + 1];
    let mut lead = String::new();
    loop {
        let code = cl_ffi::cl_styles_border(
            name.as_bytes(),
            text.as_bytes(),
            &replies,
            lead.as_bytes(),
            &mut offsets,
            &mut dst,
        )
        .unwrap();
        assert_ne!(code, u64::MAX);
        record("border");
        let p = code as u32 as usize;
        let word = || &text[offsets[2 * p] as usize..offsets[2 * p + 1] as usize];
        match code >> 32 {
            0 => {
                let mut word = [0];
                let kind = cl_ffi::cl_styles_border_part(&dst[..p], slot, &mut word).unwrap();
                record("border_part");
                return Ok(match kind {
                    0 => {
                        let start = word[0] as u32 as usize;
                        let size = (word[0] >> 32) as usize;
                        let part = std::str::from_utf8(&dst[..p][start..][..size]).unwrap();
                        Expr::Str(part.to_owned(), span)
                    }
                    1 => {
                        record("component_width");
                        Expr::Number(f64::from_bits(word[0]), span)
                    }
                    _ => panic!("invalid border component"),
                });
            }
            1 => {
                let (id, detail) = std::str::from_utf8(&dst[..p])
                    .unwrap()
                    .split_once('\0')
                    .unwrap();
                let id = match id {
                    "lower-css-shorthand" => "lower-css-shorthand",
                    "forma-unknown-token" => "forma-unknown-token",
                    _ => panic!("invalid border diagnostic"),
                };
                return crate::err(id, detail, span);
            }
            2 => {
                let mut probe = StyleProps::default();
                replies[p] = match probe
                    .set_dynamic(StyleId::BorderColorTop, &StyleValue::Text(word().into()))
                {
                    Ok(_) => 1,
                    Err(_) => 2,
                }
            }
            3 => {
                let start = u32::from_le_bytes(dst[..4].try_into().unwrap()) as usize;
                let mut bytes = vec![0; dst.len()];
                let len = cl_ffi::cl_styles_border_hint(
                    name.as_bytes(),
                    text.as_bytes(),
                    word().as_bytes(),
                    u32::try_from(start).unwrap(),
                    &mut bytes,
                )
                .unwrap();
                record("border_hint");
                assert_ne!(len, u32::MAX);
                bytes.truncate(len as usize);
                lead = String::from_utf8(bytes).unwrap();
                replies[p] = if len == 0 { 4 } else { 3 };
            }
            4 => {
                let w = word();
                replies[p] = 8
                    + u8::from(theme::bound())
                    + 2 * u8::from(theme::names(w))
                    + 4 * u8::from(scale::is_base(w))
                    + 8 * u8::from(theme::measure(w, |k, _| k == theme::Kind::Length).is_some());
            }
            _ => panic!("invalid border service"),
        }
    }
}
