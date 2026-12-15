use crate::*;

fn accepted<T: Record>(v: &T, d: &Descriptor) -> Result<(), Invalid> {
    let spec = d.ca_spec();
    let mut packet = vec![1, T::TAG];
    v.write(&mut packet)?;
    let mut h = vec![0; spec.len() * 3 + packet.len() / 4 + 512];
    loop {
        let code =
            ca_boundary::ffi::ca_record_status(&spec, &packet, T::TAG as u32, &mut h).unwrap();
        if code == 13 {
            h.resize(h.len() * 2, 0);
            continue;
        }
        if code == 0 {
            return Ok(());
        }
        return Err([
            Invalid::Version,
            Invalid::Length,
            Invalid::Tag,
            Invalid::Trailing,
            Invalid::Number,
            Invalid::Text,
            Invalid::Source,
            Invalid::Collection,
            Invalid::Shape,
            Invalid::Projection,
            Invalid::Span,
            Invalid::Page,
        ][code as usize - 1]);
    }
}
macro_rules! port {
    ($tag:literal $ty:ident) => {
        impl Record for $ty {
            const TAG: u8 = $tag;
            fn validate(&self, d: &Descriptor) -> Result<(), Invalid> {
                accepted(self, d)
            }
        }
    };
}
port!(1 Batch);
port!(2 Delta);
port!(3 Ticket);
port!(4 Anchor);
port!(5 Demand);
port!(6 Ack);
port!(7 Refusal);
port!(8 Receipt);
port!(9 Resume);
port!(10 ApplyReply);
