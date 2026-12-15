fn save(op: u8, packet: Packet, answer: impl AsRef<[u8]>) {
    use std::io::Write;
    let mut v = vec![op];
    for data in [&packet.0[..], answer.as_ref()] {
        v.extend((data.len() as u32).to_le_bytes());
        v.extend(data);
    }
    let file = std::env::var("ROUTESPEC_CAPTURE").unwrap();
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)
        .unwrap()
        .write_all(&v)
        .unwrap();
}
