mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}
fn main() {
    let (mut seed, mut borrowed, mut attached, mut failed) = (0x4a8722383e500d34u64, 0, 0, 0);
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let vm = seed % 31 != 0;
        let (get, ok, bind, present) = (
            if seed & 1 == 0 {
                0
            } else {
                (seed >> 32) as i32
            },
            seed & 2 == 0,
            if seed & 4 == 0 { 0 } else { -1 },
            seed & 8 != 0,
        );
        let mut op = k::ah_vm_query(vm).unwrap();
        if vm {
            assert_eq!(op, 1);
            op = k::ah_vm_complete(op, get, ok).unwrap();
            if get != 0 || !ok {
                assert_eq!(op, 2);
                op = k::ah_vm_complete(op, bind, present).unwrap();
            }
        }
        let want = if !vm {
            0
        } else if get == 0 && ok {
            3
        } else if bind == 0 && present {
            4
        } else {
            0
        };
        match want {
            3 => borrowed += 1,
            4 => attached += 1,
            _ => failed += 1,
        }
        assert_eq!(want, op);
        assert_eq!(k::ah_vm_release(op).unwrap(), want == 4);
    }
    println!("1000000 {borrowed} {attached} {failed}");
}
