fn encode_registered<T: Data>(value: &T) -> Vec<u8> {
    let Some((tag, array, _)) = T::__look_layout() else {
        return data::encode(value);
    };
    let mut dst = vec![0; std::mem::size_of::<T>()];
    assert!(gc::gc_looks_encode(tag, array, &value.__look_words(), &mut dst).unwrap());
    dst
}

fn decode_registered<T: Data>(bytes: &[u8], operation: u32) -> Result<T, data::DecodeError> {
    if operation == 1 {
        return data::decode(bytes);
    }
    let (_, _, n) = T::__look_layout().unwrap();
    let (tag, array) = match operation {
        2..=12 => (operation - 2, false),
        13..=23 => (operation - 13, true),
        _ => unreachable!(),
    };
    let mut dst = vec![0; n];
    let status = gc::gc_looks_decode(tag, array, bytes, &mut dst).unwrap();
    let at = (status >> 32) as usize;
    match status as u32 {
        0 => Ok(T::__look_build(&dst)),
        1 => Err(data::DecodeError::End { at }),
        2 => Err(data::DecodeError::Invalid { at, what: "a bool" }),
        3 => Err(data::DecodeError::Invalid {
            at,
            what: "the end of the value",
        }),
        _ => unreachable!(),
    }
}
