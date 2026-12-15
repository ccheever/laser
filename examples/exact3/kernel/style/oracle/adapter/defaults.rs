fn ks_default_text(
    mode: u32,
    codec: &Codec,
    value: &serde_json::Value,
    field: &str,
    colors: &[[String; 8]],
) -> String {
    let (kind, detail) = codec.ks_kind();
    let (ty, text, data) = ks_raw_default(value);
    let roles = ks_roles(colors);
    let mut dst = vec![0; 64];
    loop {
        let n = laser_style::ks_schema_default(
            mode,
            kind,
            ty,
            detail.as_bytes(),
            field.as_bytes(),
            text.as_bytes(),
            &data,
            &roles,
            &mut dst,
        )
        .unwrap();
        match n {
            -1 => panic!("invalid schema default transport"),
            n if n < 0 => dst.resize((-2 - n) as usize, 0),
            n if n > i64::from(u32::MAX) => panic!(
                "{}",
                std::str::from_utf8(&dst[..(n as u32) as usize]).unwrap()
            ),
            n => {
                dst.truncate(n as usize);
                return String::from_utf8(dst).unwrap();
            }
        }
    }
}
impl Codec {
    fn default_expr(&self, value: &serde_json::Value, field: &str) -> String {
        ks_default_text(0, self, value, field, &[])
    }
}
fn default_of(
    codec: &Codec,
    default: &serde_json::Value,
    field: &str,
    colors: &[[String; 8]],
) -> String {
    ks_default_text(1, codec, default, field, colors)
}
pub fn role_default(colors: &[[String; 8]], name: &str, field: &str) -> String {
    ks_default_text(
        2,
        &Codec::ColorValue,
        &serde_json::Value::String(name.into()),
        field,
        colors,
    )
}
