pub(crate) fn status(r: gd_ffi::GDReader) -> Result<(), DecodeError> {
    use DecodeError::*;
    let (ty, tag, at) = (r.ty, r.tag, r.at as usize);
    Err(match r.code {
        0 => return Ok(()),
        1 => End { at },
        2 => Invalid {
            at,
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
            len: r.why as usize,
        },
        7 => Reshaped { ty },
        other => panic!("unexpected K status {other}"),
    })
}
