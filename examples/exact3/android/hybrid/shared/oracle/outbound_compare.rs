mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}

fn main() {
    let (mut removed, mut skipped, mut found) = (0, 0, 0);
    for seed in 0..1_000_000u64 {
        let mode = (seed % 4) as u32;
        let width = (1 + seed / 4 % 3) as u32;
        let mut st = [0, 0xfffffff0 + seed];
        let mut rows = [[0; 15]; 3];
        let mut expected = Vec::new();
        let wanted = seed % 5;
        let mut live = [true; 3];
        for i in 0..3 {
            let id = if i == 1 { seed % 7 } else { seed % 3 };
            let lengths = [3, seed % 50, 1, 7, 9, (seed << 17) + i];
            let mut plan = [0; 6];
            let first = st[1];
            let payload = first + 48;
            let end = payload + lengths.iter().sum::<u64>() - 1;
            assert!(k::ah_outbound_reserve(&st, width, id, &lengths, &mut plan).unwrap());
            let mut b = [0; 48];
            assert_eq!(k::ah_outbound_prefix(&lengths, 0, &mut b).unwrap(), 48);
            assert!(b
                .iter()
                .copied()
                .eq(lengths.into_iter().flat_map(u64::to_le_bytes)));
            let page = i / width as u64;
            assert_eq!(
                plan,
                [page, (i % width as u64 + 1) * 5, id, first, payload, end]
            );
            assert!(k::ah_outbound_publish(
                &mut st,
                width,
                page,
                &mut rows[page as usize],
                &plan,
                &[end, end]
            )
            .unwrap());
            assert_eq!(st, [i + 1, end]);
            expected.push([id, first, payload, end]);
        }
        let mut cursor = [0; 7];
        let mut hit = [0; 4];
        assert!(k::ah_outbound_begin(&st, width, mode, wanted, &mut cursor).unwrap());
        for (i, d) in expected.iter().enumerate() {
            let page = i / width as usize;
            let code =
                k::ah_outbound_scan(&mut cursor, page as u64, &mut rows[page], &mut hit).unwrap();
            if mode == 0 || mode == 3 || d[0] == wanted {
                assert_eq!(code, 3);
                assert_eq!(hit, *d);
                found += 1;
                if mode >= 2 {
                    removed += 1;
                    live[i] = false;
                }
            } else {
                assert_eq!(code, 2);
                skipped += 1;
            }
        }
        assert_eq!(
            k::ah_outbound_scan(&mut cursor, 0, &mut [], &mut hit).unwrap(),
            1
        );
        assert!(k::ah_outbound_begin(&st, width, 0, 0, &mut cursor).unwrap());
        for (i, remains) in live.into_iter().enumerate() {
            let page = i / width as usize;
            assert_eq!(
                k::ah_outbound_scan(&mut cursor, page as u64, &mut rows[page], &mut hit).unwrap(),
                if remains { 3 } else { 2 }
            );
        }
    }
    println!("1000000 {removed} {skipped} {found}");
}
