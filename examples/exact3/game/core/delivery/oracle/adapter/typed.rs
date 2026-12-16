// For open callers Data::decode supplies the field order and constructs T. The reader borrows
// the original bytes. Only slices, offsets and numeric operations enter K.
fn materialize<T: Data>(payload: &[u8], cue: bool) -> Result<T, DecodeError> {
    fn read<const CUE: bool>(
        bytes: &[u8],
        at: &mut usize,
        op: u32,
        arg: u64,
    ) -> Result<u64, DecodeError> {
        let field = if CUE {
            gc::gc_cue_read
        } else {
            gc::gc_message_read
        };
        let r = field(bytes, u32::try_from(*at).unwrap(), op, arg).unwrap();
        *at = r.pos as usize;
        Ok(checked(r)?.ty)
    }

    if let Some(value) = T::delivery_leaf(payload, registered_leaf) {
        return value;
    }
    if let Some(value) = T::delivery_custom(payload, registered_custom) {
        return value;
    }
    let mut reader =
        data::Reader::delivery(payload, if cue { read::<true> } else { read::<false> });
    let value = T::decode(&mut reader)?;
    reader.finish()?;
    Ok(value)
}

fn registered_custom(src: &[u8]) -> Result<(u8, i32, Vec<u8>, String), DecodeError> {
    let mut dst = vec![0; src.len()];
    let row = crate::registered::payload::gc_registered_custom(
        src,
        0,
        src.len().try_into().unwrap(),
        &mut dst,
    )
    .unwrap();
    decode_status(row.code, row.at, row.why)?;
    dst.truncate((row.body + row.name) as usize);
    let name = dst.split_off(row.body as usize);
    Ok((row.tag, row.integer, dst, String::from_utf8(name).unwrap()))
}
