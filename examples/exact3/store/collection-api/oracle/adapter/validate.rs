use crate::{transport::Raw, *};

fn accepted<T: Record + Raw>(v: &T, d: &Descriptor) -> Result<(), Invalid> {
    let spec = d.ca_spec();
    let mut h = crate::transport::Words::new(8);
    if T::TAG <= 2 {
        h = crate::transport::Words::short();
    }
    let root = u32::try_from(v.lower(&mut h)).map_err(|_| Invalid::Length)?;
    let top = h.len();
    h.resize(top + spec.len() * 3 + 128, 0);
    loop {
        let code = ca_boundary::ffi::ca_typed_status(
            &spec,
            u32::try_from(top).map_err(|_| Invalid::Length)?,
            T::TAG as u32,
            root,
            &mut h,
        )
        .unwrap();
        if code != 13 {
            return crate::status(code);
        }
        h.resize(h.len() * 2, 0);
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
