use crate::transport::{read_typed, write_typed, Raw};

macro_rules! bridge {
    ($t:ty,$kind:literal) => {
        impl Wire for $t {
            fn read(input: &mut &[u8]) -> Result<Self, Invalid> {
                read_typed(input, $kind)
            }
            fn write(&self, out: &mut Vec<u8>) -> Result<(), Invalid> {
                write_typed(out, self, $kind)
            }
        }
    };
}
bridge!(Value, 1);
bridge!(Position, 2);
bridge!(Cut, 3);
bridge!(Span, 4);
bridge!(Ticket, 5);
bridge!(Row, 6);
bridge!(Page, 7);
bridge!(Mark, 8);
bridge!(DeltaEdit, 9);
bridge!(Delta, 10);
bridge!(Advance, 11);
bridge!(SourceState, 12);
bridge!(Batch, 13);
bridge!(Identity, 14);
bridge!(Located, 15);
bridge!(Anchor, 16);
bridge!(Demand, 17);
bridge!(Counts, 18);
bridge!(Ack, 19);
bridge!(Size, 20);
bridge!(DemandSize, 21);
bridge!(Refusal, 22);
bridge!(ApplyReply, 23);
bridge!(Resume, 24);
bridge!(Edge, 25);
bridge!(Presented, 26);
bridge!(Insert, 27);
bridge!(Delete, 28);
bridge!(Move, 29);
bridge!(Update, 30);
bridge!(Edit, 31);
bridge!(Changes, 32);
bridge!(Receipt, 33);
bridge!(Durability, 34);
bridge!(Coverage, 35);
bridge!(EdgeState, 36);

impl Refusal {
    pub fn remedy(&self) -> &'static str {
        use std::sync::OnceLock;
        static INTERN: [OnceLock<String>; 29] = [const { OnceLock::new() }; 29];
        let mut h = crate::transport::Words::new(8);
        let v = self.lower(&mut h);
        let tag = h[v as usize] as usize;
        let mut dst = [0; 128];
        let n = ca_boundary::ffi::ca_remedy_text(tag as u32, &mut dst).unwrap();
        let s = std::str::from_utf8(&dst[..n as usize]).unwrap();
        INTERN[tag].get_or_init(|| s.to_owned())
    }
}
pub(crate) fn store_tag(error: StoreRefusal) -> u32 {
    use StoreRefusal::*;
    let tag = match error {
        KeyOutOfBounds { .. } => 0,
        ReservedKey => 1,
        BatchOutOfBounds => 2,
        Superseded { .. } => 3,
        Busy => 4,
        Full => 5,
        HostFailure(_) => 6,
        AccessDenied(_) => 7,
        NotAByteStore => 8,
        UnsupportedFormat { .. } => 9,
        DifferentStoreKind { .. } => 10,
        DifferentPartition => 11,
        CannotRecover(_) => 12,
    };
    tag
}
pub fn store_refusal(error: StoreRefusal) -> Refusal {
    let tag = store_tag(error);
    let code = ca_boundary::ffi::ca_store_code(tag).unwrap();
    Refusal::lift(&[code.into(), 0], 0)
}
