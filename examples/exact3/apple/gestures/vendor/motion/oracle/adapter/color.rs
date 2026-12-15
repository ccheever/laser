//! Color value and text adapters.
pub mod css;
use crate::property::Value;
use laser_motion as k;

/// Resolve a color for animation.
pub fn parse(text: &str) -> Option<Value> {
    let mut row = [0.; 4];
    let tag = k::motion_color_parse(text.as_bytes(), css::links(), &mut row).unwrap();
    let [x, y, z, w] = row;
    match tag {
        0 => None,
        1 | 2 => Some(Value {
            x,
            y,
            z,
            w,
            oklab: tag == 2,
        }),
        _ => unreachable!(),
    }
}
/// Serialize a motion color.
pub fn css(v: Value) -> String {
    let n = k::motion_color_css(&v.to_k(), &mut []).unwrap();
    let mut buf = vec![0; usize::try_from(n.needed).unwrap()];
    let r = k::motion_color_css(&v.to_k(), &mut buf).unwrap();
    assert_eq!(r.status, 0);
    String::from_utf8(buf).unwrap()
}
