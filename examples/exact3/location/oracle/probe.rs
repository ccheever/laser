use exact_location::WindowPolicy;
mod k {
    include!(env!("LOC_BINDINGS"));
}
fn main() {
    let mut state = 0x918541a7_u32;
    for i in 0..10000 {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let n = if i < 8 { i } else { state };
        assert_eq!(
            k::loc_policy(n).unwrap(),
            WindowPolicy::from_u32(n).as_u32()
        );
    }
    println!("10000 policy conversions matched");
    let mut mem = vec![0; 8192];
    let mut trials = 0;
    for (op, raw, cfg) in [
        (5, "abcd", ""),
        (14, "/docs/3#part", "doc|/docs/:id|id:3:1|M"),
        (17, "bad", "root|/||M"),
        (15, "/", "root|/||M"),
    ] {
        let exec = |a: &mut [u32]| k::loc_run(a, op, raw.as_bytes(), &[], cfg.as_bytes()).unwrap();
        let result = exec(&mut mem);
        let used = mem[0] as usize;
        let header = mem[..5].to_owned();
        for n in 32..used {
            let _ = exec(&mut mem[..n]);
            assert_eq!(mem[1], 1, "capacity {n} op {op}");
            assert_eq!(exec(&mut mem), result);
            assert_eq!(&mem[..5], header);
            trials += 1;
        }
    }
    println!("{trials} short loans and retries matched");
    for raw in [
        &[0xc0, 0x80][..],
        &[0xed, 0xa0, 0x80],
        &[0xff],
        &[0xf4, 0x90, 0x80, 0x80],
    ] {
        assert_eq!(k::loc_run(&mut mem, 5, raw, &[], &[]).unwrap(), 0);
        assert_eq!(mem[2], 4);
    }
    println!("4 invalid UTF-8 inputs refused");
    let raw = b"/?foo=3&other=%ff&foo=4";
    let mut replies = Vec::new();
    for expected in ["foo", "other", "foo"] {
        let _ = k::loc_call(&mut mem, 51, raw, &replies, &[]).unwrap();
        assert_eq!(mem[27], 3);
        let p = mem[28] as usize;
        assert!(mem[p + 1..][..mem[p] as usize]
            .iter()
            .copied()
            .eq(expected.bytes().map(u32::from)));
        replies.push((expected == "foo") as u8);
    }
    k::loc_call(&mut mem, 51, raw, &replies, &[]).unwrap();
    assert_eq!((mem[27], mem[2]), (0, 7));
    let cfg = b">|/n/:id|target|dst:id|307";
    k::loc_call(&mut mem, 52, b"/n/1?x", &[], cfg).unwrap();
    assert_eq!(mem[27], 4);
    let mut ack = 10u64.to_le_bytes().to_vec();
    ack.extend(b"/path/:dst");
    let p = k::loc_call(&mut mem, 52, b"/n/1?x", &ack, cfg).unwrap() as usize;
    assert_eq!((mem[27], mem[2], mem[8]), (0, 0, 307));
    assert!(mem[p + 1..][..mem[p] as usize]
        .iter()
        .copied()
        .eq("/path/1?x".bytes().map(u32::from)));
    println!("4 ordered callback requests and completions matched");
}
