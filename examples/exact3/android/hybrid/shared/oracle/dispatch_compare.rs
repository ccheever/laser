mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}

fn main() {
    let (mut revoked, mut sent, mut skipped) = (0, 0, 0);
    for seed in 0..1_000_000u64 {
        let width = (seed % 3 + 1) as u32;
        let start = 0xffffffff - seed % 7;
        let mut rows = [[0u64; 24]; 3];
        let mut frozen = [[0u64; 12]; 3];
        let mut revokes = Vec::new();
        let mut frames = Vec::new();
        let mut cursor = [0; 6];
        let mut span = [0; 2];
        let mut prefix = [0; 12];
        assert!(
            k::ah_dispatch_begin(&[seed + 10, 3, start + 300, 0, 0], width, &mut cursor).unwrap()
        );
        for i in 0..3 {
            let page = i / width as usize;
            let at = i % width as usize * 8;
            let id = seed + 1 + i as u64;
            let first = start + i as u64 * 100;
            let len = if seed % 11 == 0 { 0 } else { 1 + seed % 99 };
            let live = seed % 13 != 0;
            let admit = (seed >> i) & 1 != 0;
            rows[page][at] = if live { id } else { 0 };
            rows[page][at + 4] = first;
            rows[page][at + 5] = len;
            assert!(k::ah_dispatch_freeze(
                &mut cursor,
                page as u64,
                &rows[page],
                admit,
                &mut frozen[page]
            )
            .unwrap());
            rows[page][at] = 0;
            if !live {
                skipped += 1;
            } else if !admit {
                let mut bytes = 8u32.to_le_bytes().to_vec();
                bytes.extend((-(id as i64)).to_le_bytes());
                revokes.push((bytes, None));
                revoked += 1;
            } else if len > 0 {
                frames.push((
                    (len as u32).to_le_bytes().to_vec(),
                    Some([first, first + len]),
                ));
                sent += 1;
            }
        }
        revokes.extend(frames);
        let mut want = revokes.into_iter();
        for _ in 0..6 {
            let page = cursor[4] / cursor[0];
            let code = k::ah_dispatch_next(
                &mut cursor,
                page,
                &frozen[page as usize],
                &mut prefix,
                &mut span,
            )
            .unwrap();
            if code == 2 {
                continue;
            }
            let (bytes, expected) = want.next().unwrap();
            assert_eq!(code as usize, bytes.len());
            assert_eq!(&prefix[..bytes.len()], bytes);
            if let Some(expected) = expected {
                assert_eq!(span, expected);
                assert_eq!(
                    k::ah_dispatch_next(
                        &mut cursor,
                        page,
                        &frozen[page as usize],
                        &mut prefix,
                        &mut span
                    )
                    .unwrap(),
                    0
                );
                span[0] = span[1];
            }
        }
        assert_eq!(want.next(), None);
        assert_eq!(
            k::ah_dispatch_next(&mut cursor, 0, &[], &mut prefix, &mut span).unwrap(),
            1
        );
    }
    println!("1000000 {revoked} {sent} {skipped}");
}
