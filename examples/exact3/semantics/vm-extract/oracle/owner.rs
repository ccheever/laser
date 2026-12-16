// Replay packets against the actual persistent owner, including its initializers.
#![allow(dead_code, unused_imports)]
include!(env!("VM_BINDINGS"));
fn read(data: &mut &[u8], n: usize) -> [u64; 11] {
    let mut packet = [0; 11];
    for slot in &mut packet[..n] {
        *slot = u64::from_le_bytes(data[..8].try_into().unwrap());
        *data = &data[8..];
    }
    packet
}
fn main() {
    let bytes = std::fs::read("oracle/packets.bin").unwrap();
    let mut data = &bytes[..];
    let mut count = 0;
    while !data.is_empty() {
        let size = u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
        let mut trace = &data[4..4 + size];
        data = &data[4 + size..];
        let mut session = host::Session::new(1).unwrap();
        session.create(0).unwrap();
        while !trace.is_empty() {
            let [n, m, tag] = <[u8; 3]>::try_from(&trace[..3]).unwrap();
            trace = &trace[3..];
            let mut packet = read(&mut trace, n as usize);
            let expected = read(&mut trace, m as usize);
            assert_eq!(session.exchange(0, &mut packet), Ok(tag as u32));
            assert_eq!(packet, expected);
        }
        session.destroy(0).unwrap();
        count += 1;
    }
    println!("{count}");
}
