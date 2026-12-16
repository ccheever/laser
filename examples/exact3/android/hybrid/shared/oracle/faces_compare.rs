mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}

fn main() {
    let (mut seed, mut sent, mut pending) = (0x78b5ad1e2b78a533u64, 0u32, false);
    let mut row = [0u32; 2];
    let (mut resets, mut full, mut drops, mut duplicates) = (0, 0, 0, 0);
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        if seed % 101 == 0 {
            assert!(k::ah_face_reset(&mut row).unwrap());
            sent = 0;
            pending = false;
            resets += 1;
        } else if seed & 1 == 0 {
            let whole = seed % 10 == 0;
            let expected = if pending {
                duplicates += 1;
                u64::MAX
            } else if whole {
                full += 1;
                0
            } else {
                sent.into()
            };
            assert_eq!(k::ah_face_start(&mut row, whole).unwrap(), expected);
            pending = true;
        } else {
            let count = (seed >> 32) as u32;
            let written = if seed % 11 == 0 {
                -1
            } else {
                (seed as i32 & 255) as i64
            };
            let ok = pending && written >= 0;
            if pending && !ok {
                drops += 1
            }
            if ok {
                sent = count
            }
            assert_eq!(k::ah_face_commit(&mut row, count, written).unwrap(), ok);
            pending = false;
        }
        assert_eq!(row, [sent, u32::from(pending)]);
    }
    println!("1000000 {resets} {full} {drops} {duplicates}");
}
