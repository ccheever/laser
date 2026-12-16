fn encode_registered<T: Data>(value: &T) -> Vec<u8> {
    let Some((tag, array, _)) = T::__look_layout() else {
        return data::encode(value);
    };
    let mut dst = vec![0; std::mem::size_of::<T>()];
    assert!(gc::gc_looks_encode(tag, array, &value.__look_words(), &mut dst).unwrap());
    dst
}

fn decode_registered<T: Data>(bytes: &[u8]) -> Result<T, data::DecodeError> {
    let Some((tag, array, n)) = T::__look_layout() else {
        return data::decode(bytes);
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
