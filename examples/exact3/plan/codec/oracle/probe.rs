include!(env!("CODEC_BINDINGS"));

fn main() {
    let input = std::fs::read("probes.bin").unwrap();
    let mut b = input.as_slice();
    while !b.is_empty() {
        let n = u32::from_le_bytes(b[0..4].try_into().unwrap()) as usize;
        let low = u64::from_le_bytes(b[4..12].try_into().unwrap());
        let high = u64::from_le_bytes(b[12..20].try_into().unwrap());
        let mode = u32::from(b[20]);
        let lent = b[21] != 0;
        let key = usize::from(b[22]);
        let entry = &b[23..23 + key];
        let data = &b[23 + key..23 + key + n];
        let mut scratch = vec![0; n * 2];
        let mut words = [0; 10];
        let tag = ffi::plan_codec_probe(data, low, high, mode, entry, lent, &mut scratch, &mut words).unwrap();
        println!("{tag} {words:?}");
        b = &b[23 + key + n..];
    }
}
