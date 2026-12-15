use crate::LowerError;
use contract_syntax::{Attr, Expr, Span};
use exact_kernel_style::StyleId;
pub use stream::Stream;

pub fn fixed(rows: &[(StyleId, &str)]) -> Vec<u8> {
    let mut stream = Stream::new();
    for &(id, value) in rows {
        stream.push(id.name(), &Expr::Str(value.into(), Span::default()));
    }
    stream.data
}
pub fn error(data: &[u8], span: Span) -> LowerError {
    let text = std::str::from_utf8(data).unwrap();
    let (id, message) = text.split_once('\0').unwrap();
    let id = match id {
        "lower-scroll-unbounded" => "lower-scroll-unbounded",
        "lower-attr-value" => "lower-attr-value",
        "lower-attr-tag" => "lower-attr-tag",
        "lower-layout-pan-cancel" => "lower-layout-pan-cancel",
        "lower-handler-tag" => "lower-handler-tag",
        "lower-dl-content" => "lower-dl-content",
        "lower-table-content" => "lower-table-content",
        "lower-route-field" => "lower-route-field",
        _ => panic!("unmapped diagnostic {id}"),
    };
    LowerError {id, message: message.into(), span}
}
pub fn checked(value: u32) -> bool {
    assert!(value<=1);
    value!=0
}
