// Feed identical calls through the current effects release and the
// segmented APIs. Make all byte and slot boundaries independent.
mod k {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}

fn append(pages: &mut [Vec<u8>], span: &mut [u64; 2], mut src: &[u8]) {
    let width = pages[0].len() as u32;
    while !src.is_empty() {
        let mut req = [0; 3];
        assert_eq!(k::ah_chunk_plan(span, width, &mut req).unwrap(), 2);
        let n = k::ah_chunk_append(span, width, req[0], &mut pages[req[0] as usize], src).unwrap();
        assert!(n > 0);
        src = &src[n as usize..];
    }
}
fn read(pages: &[Vec<u8>], span: &mut [u64; 2], dst: &mut Vec<u8>) {
    let width = pages[0].len() as u32;
    while span[0] != span[1] {
        let mut req = [0; 3];
        let mut buf = [0; 3];
        assert_eq!(k::ah_chunk_plan(span, width, &mut req).unwrap(), 2);
        let n = k::ah_chunk_read(span, width, req[0], &pages[req[0] as usize], &mut buf).unwrap();
        assert!(n > 0);
        dst.extend(&buf[..n as usize]);
    }
}
fn calls(width: usize, slots: usize, mask: u32) {
    let mut pages = vec![vec![0; width]; 256_usize.div_ceil(width)];
    let mut bank = vec![vec![0; 8 * slots]; 5_usize.div_ceil(slots)];
    let mut frozen = vec![vec![0; 4 * slots]; bank.len()];
    let mut small = [0; 45];
    let mut data = [0; 256];
    let mut st = [0; 5];
    let admitted = std::array::from_fn::<_, 5, _>(|i| ((mask >> i) & 1) as u8);
    for i in 0..5 {
        let cap = i + 42;
        let script = i + 15;
        let args = vec![i as u8; i as usize];
        let mutate = i % 2 == 0;
        assert_eq!(
            k::ah_local_issue(
                &mut small, &mut data, cap, 17, mutate, false, b"test", b"fn", &args, script, 9
            )
            .unwrap(),
            1
        );
        let mut plan = [0; 5];
        assert_eq!(
            k::ah_call_segment_reserve(&st, slots as u32, 4, 2, i, &mut plan).unwrap(),
            1
        );
        let mut prefix = [0; 24];
        assert!(k::ah_call_segment_prefix(plan[2], 17, mutate, 4, 2, &mut prefix).unwrap());
        let mut span = [plan[3], plan[4]];
        for src in [&prefix[..20], b"test", &prefix[20..], b"fn", &args] {
            append(&mut pages, &mut span, src);
        }
        assert!(k::ah_call_segment_publish(
            &mut st,
            slots as u32,
            &plan,
            &span,
            plan[0],
            &mut bank[plan[0] as usize],
            cap,
            false,
            script,
            9
        )
        .unwrap());
        assert_eq!(st, small[..5]);
    }
    let mut want = [0; 256];
    let n =
        k::ah_local_calls_take_local_calls(&mut small, &data, &admitted, &mut want, &mut [0; 5])
            .unwrap();
    let mut c = [0; 6];
    assert!(k::ah_dispatch_begin(&st, slots as u32, &mut c).unwrap());
    for (i, &allow) in admitted.iter().enumerate() {
        let page = i / slots;
        assert!(k::ah_dispatch_freeze(
            &mut c,
            page as u64,
            &bank[page],
            allow != 0,
            &mut frozen[page]
        )
        .unwrap());
    }
    let mut release = [0; 3];
    assert!(k::ah_call_segment_take(&mut bank[0], 0, 1, &mut release).unwrap());
    assert_eq!(release, [42, 15, 9]);
    assert!(!k::ah_call_segment_take(&mut bank[0], 0, 1, &mut release).unwrap());
    let mut result = Vec::new();
    let mut span = [0; 2];
    let mut prefix = [0; 12];
    for _ in 0..10 {
        let page = c[4] / c[0];
        let op = k::ah_dispatch_next(&mut c, page, &frozen[page as usize], &mut prefix, &mut span)
            .unwrap();
        match op {
            2 => continue,
            4 | 12 => result.extend(&prefix[..op as usize]),
            _ => panic!("invalid dispatch {op}"),
        }
        read(&pages, &mut span, &mut result);
    }
    assert_eq!(
        k::ah_dispatch_next(&mut c, 0, &[], &mut prefix, &mut span).unwrap(),
        1
    );
    assert_eq!(result, &want[..n as usize]);
}

fn http(width: usize) {
    let mut pages = vec![vec![0; width]; 256_usize.div_ceil(width)];
    let mut st = [0; 2];
    let mut rows = [[0; 5]; 3];
    let mut loans = [0; 2];
    let mut ids = [0; 2];
    let lengths = [3, 1, 1, 1, 1, 2];
    let src = b"GET/kv\0\xff";
    for (i, id) in [0, 1, 0].into_iter().enumerate() {
        loans[0] = id;
        let mut reply = [0; 2];
        let mut plan = [0; 6];
        assert!(k::ah_outbound_reserve(&st, 1, id, &lengths, &mut plan).unwrap());
        let mut span = [plan[3], plan[5]];
        while span[0] < plan[4] {
            let mut prefix = [0; 7];
            let n = k::ah_outbound_prefix(&lengths, span[0] - plan[3], &mut prefix).unwrap();
            assert!(n > 0);
            append(&mut pages, &mut span, &prefix[..n as usize]);
        }
        append(&mut pages, &mut span, src);
        let code = k::ah_exchange_issue(&mut loans, &mut ids, false, &mut reply).unwrap();
        assert_eq!(code, if i == 2 { 2 } else { 1 });
        assert_eq!(reply, [id, id + 1]);
        assert!(k::ah_outbound_publish(&mut st, 1, i as u64, &mut rows[i], &plan, &span).unwrap());
    }
    let mut c = [0; 7];
    let mut hit = [0; 4];
    for mode in [2, 3] {
        assert!(k::ah_outbound_begin(&st, 1, mode, 0, &mut c).unwrap());
        for (i, row) in rows.iter_mut().enumerate() {
            let op = k::ah_outbound_scan(&mut c, i as u64, row, &mut hit).unwrap();
            if (i == 1) == (mode == 2) {
                assert_eq!(op, 2);
                continue;
            }
            assert_eq!(op, 3);
            let mut header = Vec::new();
            let mut data = Vec::new();
            read(&pages, &mut [hit[1], hit[2]], &mut header);
            read(&pages, &mut [hit[2], hit[3]], &mut data);
            let lens: Vec<_> = header
                .chunks_exact(8)
                .map(|a| u64::from_le_bytes(a.try_into().unwrap()))
                .collect();
            assert_eq!(lens, lengths);
            assert_eq!(data, src);
            let mut decoded = [0; 8];
            assert!(k::ah_http_unpack(&lens, &data, &mut [0; 12], &mut decoded).unwrap() >= 0);
            assert_eq!(&decoded, src);
        }
        assert_eq!(c[6], if mode == 2 { 2 } else { 1 });
    }
}
fn main() {
    for width in 1..=64 {
        for slots in 1..=5 {
            for mask in 0..32 {
                calls(width, slots, mask);
            }
        }
        http(width);
    }
    println!("10240 call batches and 64 HTTP batches passed");
}
