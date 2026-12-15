fn packet(a: &View, b: &View) -> Vec<u8> {
    use crate::storage::RecordLoan;
    fn part(data: &mut Vec<u8>, bytes: &[u8]) {
        data.extend(
            u32::try_from(bytes.len())
                .expect("bounded view")
                .to_be_bytes(),
        );
        data.extend(bytes);
    }
    let mut bytes = vec![];
    for (pos, r) in a.rows.iter().chain(b.rows.iter()) {
        part(&mut bytes, &r.key);
        part(&mut bytes, pos);
        part(
            &mut bytes,
            &RecordLoan::located(&r.value.at)
                .frame(false)
                .expect("held position"),
        );
        part(
            &mut bytes,
            &RecordLoan::row(&r.value.row)
                .write(true, false)
                .expect("held row"),
        );
    }
    bytes
}
