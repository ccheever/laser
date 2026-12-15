fn slot_bytes(slots:&[(String,Value)]) -> Vec<u8> {
    let mut bytes=Vec::new();
    for (name,value) in slots {
        bytes.extend_from_slice(&u32::try_from(name.len()).unwrap().to_le_bytes());
        bytes.extend_from_slice(name.as_bytes());
        bytes.extend(prefix(value));
    }
    bytes
}
