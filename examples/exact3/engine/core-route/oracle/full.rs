// Replay every direct call from the Rust tests, in order, with grow/retry.
fn decode(s: &str) -> Vec<u8> {
    s.as_bytes()
        .chunks_exact(2)
        .map(|x| u8::from_str_radix(std::str::from_utf8(x).unwrap(), 16).unwrap())
        .collect()
}
fn main() {
    let mut plan = vec![];
    let mut a = vec![0; 4096];
    let mut count = 0;
    for line in std::fs::read_to_string(std::env::args().nth(1).unwrap())
        .unwrap()
        .lines()
    {
        let xs: Vec<_> = line.split(' ').collect();
        if xs[0] == "plan" {
            plan = decode(xs[1])
                .chunks_exact(4)
                .map(|x| u32::from_le_bytes(x.try_into().unwrap()))
                .collect();
            continue;
        }
        let raw = decode(xs[2]);
        let mode = xs[1].parse().unwrap();
        let code = xs[3].parse().unwrap();
        loop {
            let value = port::cr_canonical(&plan, &raw, mode, b"", &mut a).unwrap();
            if a[1] != 0 {
                a.resize(2 * a.len(), 0);
                continue;
            }
            let text = |p: u32| {
                let i = p as usize;
                a[i + 1..i + 1 + a[i] as usize]
                    .iter()
                    .map(|&b| b as u8)
                    .collect::<Vec<_>>()
            };
            assert_eq!(a[2], code, "at {count} {line}");
            assert_eq!(
                text(if code == 0 { value } else { a[3] }),
                decode(xs[4]),
                "at {count} {line}"
            );
            if code != 0 {
                assert_eq!(text(a[4]), decode(xs[5]), "at {count} {line}")
            }
            break;
        }
        count += 1;
    }
    println!("{count}")
}
