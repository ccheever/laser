mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}

fn main() {
    let (mut second, mut large, mut consumed) = (0, 0, 0);
    for seed in 0..1_000_000u64 {
        let n = seed.wrapping_mul(0xda58cd000011fbe3) % (1 << 42);
        let width = seed % 7 + 1;
        let start = seed * 883471;
        let mut st = [n + 99, n, start, 4, 0];
        let ticket = st[0] + 1;
        let mut plan = [0; 5];
        let mut rows = [0; 56];
        let (package, name, args) = (seed, seed * 17, n % 333);
        let after = start + 24 + package + name + args;
        assert_eq!(
            k::ah_call_segment_reserve(&st, width as u32, package, name, args, &mut plan).unwrap(),
            1
        );
        assert_eq!(plan, [n / width, (n % width + 1) * 8, ticket, start, after]);
        let mut prefix = [0; 24];
        let live = seed & 1 == 0;
        assert!(k::ah_call_segment_prefix(ticket, n, live, package, name, &mut prefix).unwrap());
        let mut want = ticket.to_le_bytes().to_vec();
        want.extend((if live { n } else { 0 }).to_le_bytes());
        want.extend((package as u32).to_le_bytes());
        want.extend((name as u32).to_le_bytes());
        assert_eq!(prefix.as_slice(), want);
        let at = (n % width * 8) as usize;
        assert!(k::ah_call_segment_publish(
            &mut st,
            width as u32,
            &plan,
            &[after, after],
            n / width,
            &mut rows,
            seed,
            live,
            n,
            88
        )
        .unwrap());
        assert_eq!(st, [ticket, n + 1, after, 4, 0]);
        assert_eq!(
            &rows[at..at + 8],
            [ticket, seed, live as u64, 0, start, after - start, n, 88]
        );
        if at > 0 {
            second += 1;
        }
        if after > u32::MAX as u64 {
            large += 1;
        }
        if seed % 3 == 0 {
            let mut answer = [0; 3];
            assert!(
                k::ah_call_segment_take(&mut rows, (at / 8) as u32, ticket, &mut answer).unwrap()
            );
            assert_eq!(answer, [seed, n, 88]);
            assert!(
                !k::ah_call_segment_take(&mut rows, (at / 8) as u32, ticket, &mut answer).unwrap()
            );
            consumed += 1;
        }
    }
    println!("1000000 {second} {large} {consumed}");
}
