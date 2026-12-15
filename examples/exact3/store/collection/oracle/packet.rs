fn packet(a: &View, b: &View) -> Vec<u8> {
    fn part(data: &mut Vec<u8>, bytes: &[u8]) {
        data.extend((u32::try_from(bytes.len()).expect("collection ABI range")).to_be_bytes());
        data.extend(bytes);
    }
    fn wire(data: &mut Vec<u8>, value: &impl Wire) {
        let at = data.len();
        data.extend([0; 4]);
        value.write(data).expect("held value");
        let n = u32::try_from(data.len() - at - 4).expect("bounded view");
        data[at..at + 4].copy_from_slice(&n.to_be_bytes());
    }
    let mut bytes = vec![];
    for (pos, r) in a.rows.iter().chain(b.rows.iter()) {
        part(&mut bytes, &r.key);
        part(&mut bytes, pos);
        wire(&mut bytes, &r.value.at);
        wire(&mut bytes, &r.value.row);
    }
    bytes
}
