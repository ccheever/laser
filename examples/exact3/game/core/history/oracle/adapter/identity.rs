// The original evolving reader and About carry field and default
// metadata that is private to the Rust data crate.
#[derive(Clone, Copy, Data)]
#[data(name = "Identity")]
struct IdentityFields {
    logic: u64,
    content: u64,
}
impl crate::data::Named for Identity {
    const NAME: &'static str = "Identity";
}
impl crate::data::SavedField for Identity {
    const INLINE: bool = true;
}
impl crate::data::Data for Identity {
    fn encode(&self, writer: &mut crate::data::Writer) {
        let mut bytes = [0; 16];
        let end = crate::history::gc_history_identity_write(&mut bytes, self.logic, self.content).unwrap();
        writer.raw(&bytes[..end as usize]);
    }
    fn decode(r: &mut crate::data::Reader) -> Result<Self, DecodeError> {
        if r.saved_fields(crate::data::fnv1a(b"Identity")).is_some() {
            let fields = IdentityFields::decode(r)?;
            return Ok(Self { logic: fields.logic, content: fields.content });
        }
        let bytes = r.rest();
        r.take(8)?;
        r.take(8)?;
        let value = crate::history::gc_history_identity_read(&bytes[..16]).unwrap();
        Ok(Self { logic: value.logic, content: value.content })
    }
    fn shape() -> Shape {
        let mut bytes = [0; 128];
        let end = crate::history::gc_history_identity_shape(&mut bytes).unwrap();
        Shape::decode(&mut crate::data::Reader::new(&bytes[..end as usize])).unwrap()
    }
    fn skip(r: &mut crate::data::Reader) -> Result<(), DecodeError> {
        IdentityFields::skip(r)
    }
    fn about() -> crate::data::About { IdentityFields::about() }
}
