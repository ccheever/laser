// Compiled solely inside the private Rust reference module.
pub(super) fn reference_schema(s: &Shape) -> bool {
    formed(s)
}

pub(super) fn reference_plain(s: &Shape, bytes: &[u8]) -> Option<String> {
    let mut r = Reader::new(bytes);
    let mut out = Limited::default();
    plain(s, &mut r, &mut out).ok()?;
    r.finish().ok()?;
    Some(out.0)
}

pub(super) fn reference_snapshot() -> impl Fn(&[u8]) -> Result<String, Refusal> {
    let p = Publications::new([Field("a", Shape::U8), Field("b", Shape::U8)]);
    move |bytes| {
        let values = p.read_snapshot(bytes)?;
        let mut text = String::new();
        object(&values, &mut text).unwrap();
        Ok(text)
    }
}

pub(super) fn reference_updates() -> impl FnMut(&str) -> (bool, Vec<u8>) {
    let mut fields = Publications::new([Field("a", Shape::U8)]);
    move |value| {
        fields.accept("a", value.to_owned());
        (std::mem::take(&mut fields.dirty), fields.snapshot().unwrap())
    }
}
