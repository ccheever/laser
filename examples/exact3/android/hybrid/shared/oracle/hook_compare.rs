mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}
fn main() {
    let (mut seed, mut bridge, mut kept, mut rejected) = (0xa15cef80259c7d7eu64, 0, 0, 0);
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let kind = (seed % 3) as u32 + 1;
        let (primary, rooted, failed) = (seed & 4 == 0, seed & 8 != 0, seed & 16 != 0);
        let request = k::ah_window_hook_begin(kind, primary, rooted).unwrap();
        assert_eq!(request & 7, kind);
        let reply = if kind == 1 {
            1
        } else {
            bridge += 1;
            if failed {
                2
            } else {
                0
            }
        };
        let flags = k::ah_window_hook_complete(request, reply).unwrap();
        if kind != 1 && failed {
            rejected += 1;
            assert_eq!(flags, 0);
        } else if primary && !rooted && kind != 2 {
            kept += 1;
            assert_eq!(flags, 3);
        } else {
            assert_eq!(flags, 1)
        }
    }
    println!("1000000 {bridge} {kept} {rejected}");
}
