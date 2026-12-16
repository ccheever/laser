pub(crate) fn status(r: gd_ffi::GDReader) -> Result<(), DecodeError> {
    status_at(r, 0)
}

pub(crate) fn window(bytes: &[u8]) -> Result<&[u8], DecodeError> {
    if !gd_ffi::gd_limit(bytes.len() as u64).unwrap() {
        return Err(DecodeError::TooLong {
            capacity: u32::MAX as usize,
            len: bytes.len(),
        });
    }
    Ok(bytes)
}

pub(crate) fn status_at(r: gd_ffi::GDReader, start: usize) -> Result<(), DecodeError> {
    use DecodeError::*;
    let (ty, tag, at) = (r.ty, r.tag, r.at as usize);
    Err(match r.code {
        0 => return Ok(()),
        1 => End { at: start + at },
        2 => Invalid {
            at: start + at,
            what: match r.why {
                1 => "a bool",
                2 => "a length within the bytes",
                3 => "a count within the bytes",
                4 => "UTF-8",
                5 => "the end of the value",
                6 => "a shape",
                7 => "a shape nested at most 64 deep",
                8 => "unique field tags; give each field its own tag",
                10 => "a count the bytes that remain can hold",
                11 => "a hole at a place the value has",
                12 => "a growing list whose items encode to at least one byte",
                other => panic!("unexpected K reason {other}"),
            },
        },
        3 => UnknownField { ty, tag },
        4 => MissingField { ty, tag },
        5 => UnknownVariant { ty, tag },
        6 => TooLong {
            capacity: at,
            len: usize::try_from(r.ty.max(u64::from(r.why))).unwrap(),
        },
        7 => Reshaped { ty },
        other => panic!("unexpected K status {other}"),
    })
}

pub(crate) fn index(n: usize) -> u32 {
    if !gd_ffi::gd_limit(n as u64).unwrap() {
        panic!(
            "a length fits in 32 bits: {:?}",
            u32::try_from(n).unwrap_err()
        );
    }
    u32::try_from(n).expect("K checked the wire range")
}
