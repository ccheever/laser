mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}

fn main() {
    let mut header = [9u32; 3];
    let mut bank = Vec::new();
    let mut reference = Vec::new();
    let mut seed = 0x9e3779b9u32;
    let mut repeated = 0;
    let mut refused = 0;
    let mut cases = 0;
    let mut cancelled = 0;
    let mut grown = 0;
    assert!(!k::ah_buffer_begin(&mut []).unwrap());
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        if i % 61 == 0 {
            assert!(k::ah_buffer_begin(&mut header).unwrap());
            reference.clear();
        }
        let bytes = seed.to_le_bytes();
        let n = (seed >> 29).min(4);
        let want = n + ((seed >> 19) & 7);
        let mut at = k::ah_buffer_reserve(&mut header, bank.len() as u32, want).unwrap();
        if (at >> 32) > 0 {
            assert_eq!(
                at >> 32,
                (2 * bank.len()).max(reference.len() + want as usize) as u64
            );
            assert_eq!(
                k::ah_buffer_view(&header, bank.len() as u32, 0).unwrap(),
                reference.len() as u64
            );
            bank.resize((at >> 32) as usize, 0);
            at = k::ah_buffer_reserve(&mut header, bank.len() as u32, want).unwrap();
            grown += 1;
        }
        assert_eq!(at, reference.len() as u64, "{i} {seed}");
        assert_eq!(
            k::ah_buffer_view(&header, bank.len() as u32, 0).unwrap(),
            u64::MAX
        );
        if seed % 19 == 0 {
            let before = header;
            assert_eq!(
                k::ah_buffer_reserve(&mut header, bank.len() as u32, 0).unwrap(),
                u64::MAX
            );
            assert_eq!(before, header);
            repeated += 1;
        }
        if seed % 13 == 0 {
            let before = header;
            assert!(!k::ah_buffer_finish(&mut header, want + 1, true).unwrap());
            assert_eq!(before, header);
            refused += 1;
        }
        let chunk = &bytes[..n as usize];
        if seed % 17 == 0 {
            assert!(k::ah_buffer_finish(&mut header, 0, false).unwrap());
            cancelled += 1;
        } else {
            if seed & 1 == 0 {
                assert!(k::ah_buffer_write(&mut header, &mut bank, chunk).unwrap());
            } else {
                bank[at as usize..at as usize + chunk.len()].copy_from_slice(chunk);
                assert!(k::ah_buffer_finish(&mut header, n, true).unwrap());
            }
            reference.extend_from_slice(chunk);
        }
        let end = k::ah_buffer_view(&header, bank.len() as u32, 0).unwrap();
        assert_eq!(&bank[..end as usize], reference.as_slice(), "{i} {seed}");
        cases += 1;
    }
    println!("{cases} {refused} {cancelled} {grown} {repeated}");
}
