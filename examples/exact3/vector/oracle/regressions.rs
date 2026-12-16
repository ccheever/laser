pub fn observations(group: usize) -> String {
    use subject::{lower::template, record};
    match group {
        0 => {
            let record = template("0 0 12 10", "M2 3L4 8Z", false).unwrap();
            let bytes = record::encode(&record);
            let answer = record::decode_runtime(&bytes).map(|r| record::encode(&r));
            let bad = template("invalid", "M0 0", true).err();
            let cut = record::decode_runtime(&bytes[..bytes.len() - 1]).err();
            format!("{answer:?} {bad:?} {cut:?}")
        }
        1 => {
            let bytes = vec![0u8; (1usize << 32) + 1];
            let errors = [65536, 65537, u32::MAX as usize, 1usize << 32, bytes.len()].map(|n| {
                let b = &bytes[..n];
                (
                    record::decode_runtime(b).err(),
                    record::validate_runtime_wire(b).err(),
                )
            });
            format!("{errors:?}")
        }
        _ => unreachable!(),
    }
}
