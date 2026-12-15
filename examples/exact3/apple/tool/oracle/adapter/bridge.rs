// Only Rust result storage crosses the boundary. The empty call requests
// the exact capacity. K decides what to write and how much to publish.
mod generated {
    include!(concat!(env!("AT_WORK"), "/abi/apple_tool.rs"));
}
pub(crate) use generated::*;

pub(crate) fn append(
    out: &mut String,
    emit: impl Fn(&mut [u8]) -> Result<i64, LaserError>,
) {
    let required = emit(&mut []).expect("K sizing");
    let mut bytes = vec![0; usize::try_from(-required).expect("K byte count")];
    let end = emit(&mut bytes).expect("K emission");
    assert_eq!(end, -required);
    out.push_str(std::str::from_utf8(&bytes).expect("K UTF-8"));
}
