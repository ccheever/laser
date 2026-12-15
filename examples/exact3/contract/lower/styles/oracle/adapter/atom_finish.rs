pub(crate) fn finish(&self, name: &str, row: &mut Map<String, Value>) -> Result<(), LowerError> {
    let fields = [
        ("padding", &self.padding),
        ("iconSize", &self.icon_size),
        ("gap", &self.gap),
    ];
    let mask = fields
        .iter()
        .enumerate()
        .fold(0, |mask, (i, (_, v))| mask | (u32::from(v.is_some()) << i));
    let style = self
        .border_style
        .map_or(0, |(solid, _)| 1 + u32::from(solid));
    let mut border = [0];
    let mut message = vec![0; name.len() + 640];
    let result = cl_ffi::cl_styles_atom_finish(
        name.as_bytes(),
        mask,
        style,
        self.border_width.is_some(),
        self.border_width.map_or(0, |(value, _)| value.to_bits()),
        &mut border,
        &mut message,
    )
    .unwrap();
    crate::tags::record("atom_finish");
    let size = result as u32;
    match result >> 32 {
        1 => {
            for (i, (key, value)) in fields.iter().enumerate() {
                if size & (1 << i) != 0 {
                    row.insert((*key).into(), json!(value.as_ref().unwrap()));
                }
            }
            if size & 8 != 0 {
                row.insert("border".into(), json!(f64::from_bits(border[0])));
            }
            Ok(())
        }
        2 => {
            let (id, detail) = std::str::from_utf8(&message[..size as usize])
                .unwrap()
                .split_once('\0')
                .unwrap();
            assert_eq!(id, "lower-atom-style");
            err("lower-atom-style", detail, self.border_width.unwrap().1)
        }
        _ => panic!("invalid measured atom fields"),
    }
}
