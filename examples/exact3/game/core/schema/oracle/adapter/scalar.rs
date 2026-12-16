// Closed scalar type conversion, shared by the erased game callbacks
// and the test entry. No Shape heuristic can select a custom Data type.
fn schema_tag<T: 'static>() -> Option<u32> {
    use std::any::TypeId;
    let id = TypeId::of::<T>();
    [
        TypeId::of::<()>(),
        TypeId::of::<bool>(),
        TypeId::of::<u32>(),
        TypeId::of::<u64>(),
        TypeId::of::<f32>(),
        TypeId::of::<f64>(),
    ]
    .iter()
    .position(|t| *t == id)
    .map(|n| n as u32)
}

fn schema_encode_scalar(tag: u32, value: &dyn std::any::Any, w: &mut Writer) {
    let bits = match tag {
        0 => 0,
        1 => u64::from(*value.downcast_ref::<bool>().unwrap()),
        2 => u64::from(*value.downcast_ref::<u32>().unwrap()),
        3 => *value.downcast_ref::<u64>().unwrap(),
        4 => u64::from(value.downcast_ref::<f32>().unwrap().to_bits()),
        5 => value.downcast_ref::<f64>().unwrap().to_bits(),
        _ => unreachable!(),
    };
    let mut dst = [0; 8];
    let n = crate::gc::gc_schema_encode_args(tag, bits, &mut dst).unwrap();
    w.raw(&dst[..n as usize]);
}

fn schema_decode_scalar(tag: u32, bytes: &[u8]) -> Result<u64, DecodeError> {
    let mut reason = [0; 64];
    let r = crate::gc::gc_schema_decode_args(tag, bytes, &mut reason).unwrap();
    let at = r.at as usize;
    match r.code {
        0 => Ok(r.bits),
        1 => Err(DecodeError::End { at }),
        2 => Err(DecodeError::Invalid {
            at,
            what: match r.why {
                1 => "a bool",
                5 => "the end of the value",
                _ => unreachable!(),
            },
        }),
        _ => panic!("invalid scalar argument transport"),
    }
}

// Use the caller's owning pointer directly. In particular a live call
// allocates one Rc and does not construct an intermediate boxed value.
macro_rules! schema_value {
    ($ptr:ident, $tag:expr, $bits:expr) => {{
        let value: $ptr<dyn std::any::Any> = match $tag {
            0 => $ptr::new(()),
            1 => $ptr::new($bits != 0),
            2 => $ptr::new($bits as u32),
            3 => $ptr::new($bits),
            4 => $ptr::new(f32::from_bits($bits as u32)),
            5 => $ptr::new(f64::from_bits($bits)),
            _ => unreachable!(),
        };
        value
    }};
}
