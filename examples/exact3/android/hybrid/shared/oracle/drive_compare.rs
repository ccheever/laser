mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}
fn main() {
    let (mut seed, mut advances, mut observed, mut framed, mut refused) =
        (0x1acd8e87007a0004u64, 0, 0, 0, 0);
    for _ in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let mode = (seed % 6) as u32;
        let (a, t, o) = (seed & 16 != 0, seed & 32 != 0, seed & 64 != 0);
        let mut want = Vec::new();
        let ok = match mode {
            1 => {
                want.extend([1, 3]);
                true
            }
            2 => {
                want.push(1);
                a && {
                    want.push(2);
                    t
                } && {
                    want.push(3);
                    o
                }
            }
            3 => {
                want.push(1);
                a && {
                    want.push(3);
                    o
                }
            }
            4 => {
                want.push(1);
                true
            }
            _ => false,
        };
        if ok {
            want.extend([4, 5]);
            framed += 1
        } else {
            want.push(0);
            refused += 1
        }
        let mut op = k::ah_motion_begin(mode).unwrap();
        for step in want {
            assert_eq!(step, op);
            let accepted = match op {
                1 => {
                    advances += 1;
                    a
                }
                2 => t,
                3 => {
                    observed += 1;
                    o
                }
                4 => seed & 128 != 0,
                _ => break,
            };
            op = k::ah_motion_complete(mode, op, accepted).unwrap();
        }
    }
    println!("1000000 {advances} {observed} {framed} {refused}");
}
