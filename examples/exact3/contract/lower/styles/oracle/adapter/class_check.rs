use crate::LowerError;
use contract_syntax::Attr;

pub fn validate(style: &str, a: &Attr) -> Result<(), LowerError> {
    let (text, nodes, _) = crate::tags::project(&a.value);
    let mut reply = 0;
    let mut hint = String::new();
    let mut dst = vec![0; style.len() + 2 * a.name.len() + 512];
    loop {
        let code = cl_ffi::cl_styles_class_check(
            style.as_bytes(),
            a.name.as_bytes(),
            &text,
            &nodes,
            hint.as_bytes(),
            reply,
            &mut dst,
        )
        .unwrap();
        crate::tags::record("class_check");
        let body = || std::str::from_utf8(&dst[..code as u32 as usize]).unwrap();
        let response = match code >> 32 {
            0 => return Ok(()),
            1 => crate::fields::placeholder_hint(&a.name),
            2 => crate::lint::css_hint(&a.name),
            3 => Some(crate::lint::active_migration_hint(&a.name, body())),
            4 => {
                let (id, message) = body().split_once('\0').unwrap();
                let id = match id {
                    "lower-style-attr" => "lower-style-attr",
                    "lower-unknown-attr" => "lower-unknown-attr",
                    _ => panic!("invalid style declaration diagnostic"),
                };
                return Err(LowerError {
                    id,
                    message: message.into(),
                    span: a.span,
                });
            }
            _ => panic!("invalid declaration reply"),
        };
        reply = if let Some(value) = response {
            hint = value;
            dst.resize(style.len() + a.name.len() + hint.len() + 512, 0);
            3
        } else {
            (code >> 32) as u32
        };
    }
}
