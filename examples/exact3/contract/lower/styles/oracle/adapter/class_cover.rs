use crate::tags::attrs::Stream;
use contract_syntax::Attr;

pub fn cover(tag: &str, attrs: &[Attr], a: &[Attr], b: &[Attr]) -> Result<bool, crate::LowerError> {
    let node = Stream::attrs(attrs);
    let first = Stream::attrs(a);
    let second = Stream::attrs(b);
    let mut reply = 0;
    loop {
        let code = cl_ffi::cl_styles_class_cover(
            tag.as_bytes(),
            &node.data,
            &first.data,
            &second.data,
            reply,
        )
        .unwrap();
        crate::tags::record("class_cover");
        match code {
            0 | 1 => return Ok(code == 1),
            2 => reply = 1 + u32::from(crate::grouped::grouped_choice(attrs, a, b)?),
            _ => panic!("invalid class cover request"),
        }
    }
}
