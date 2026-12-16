mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}

fn main() {
    let (mut split, mut wide, mut short) = (0, 0, 0);
    for seed in 0..1_000_000u64 {
        let start = match seed % 3 {
            0 => u32::MAX as u64 - seed % 17,
            1 => u64::MAX - 64 - seed % 17,
            _ => seed,
        };
        let end = start + 1 + seed % 32;
        let width = seed / 7 % 32 + 1;
        let page = start / width;
        let offset = (start % width) as usize;
        let need = ((end - start) as usize).min(width as usize - offset);
        let mut req = [0; 3];
        let mut span = [start, end];
        assert_eq!(k::ah_chunk_plan(&span, width as u32, &mut req).unwrap(), 2);
        assert_eq!(req, [page, offset as u64, (offset + need) as u64]);
        let mut bank = [0; 32];
        let mut want = bank;
        let buf = std::array::from_fn::<_, 32, _>(|i| (seed as u8).wrapping_add(i as u8));
        let size = (seed / 11 % 31 + 1) as usize;
        let n = need.min(size);
        let got =
            k::ah_chunk_append(&mut span, width as u32, page, &mut bank, &buf[..size]).unwrap();
        assert_eq!(got, n as i64);
        want[offset..offset + n].copy_from_slice(&buf[..n]);
        assert_eq!(bank, want);
        assert_eq!(span, [start + n as u64, end]);
        let mut read = [start, end];
        let mut result = [0; 32];
        assert_eq!(
            k::ah_chunk_read(
                &mut read,
                width as u32,
                page,
                &bank[..offset + n],
                &mut result
            )
            .unwrap(),
            got
        );
        assert_eq!(&result[..n], &buf[..n]);
        assert_eq!(read, span);
        if need < (end - start) as usize {
            split += 1;
        }
        if end > u32::MAX as u64 {
            wide += 1;
        }
        if n < need {
            short += 1;
        }
    }
    println!("1000000 {split} {wide} {short}");
}
