// Decode every submitted frame with the vendored device owner and require
// its canonical re-encoding to match the original Metal test's full input.
#[allow(dead_code, unused_imports)]
mod device {
    include!(concat!(env!("GM_WORK"), "/case-abi/case_device.rs"));
}
#[allow(dead_code, unused_imports)]
mod ticks {
    include!(concat!(env!("GM_WORK"), "/abi/ticks.rs"));
}

fn word(bytes: &[u8]) -> u64 {
    u64::from_le_bytes(bytes[..8].try_into().unwrap())
}

fn main() {
    let mut frames = 0;
    let mut commands = 0;
    let mut bytes = 0;
    let mut probes = 0;
    let mut conversions = 0;
    let mut arena: Vec<u32> = Vec::new();
    let mut dst = Vec::new();
    let vectors = std::fs::read_to_string("oracle/ticks.tsv").unwrap();
    for path in std::env::args().skip(1) {
        let data = std::fs::read(&path).unwrap();
        let mut input = data.as_slice();
        while !input.is_empty() {
            let (kind, a, b, len) = (
                input[0],
                word(&input[1..]),
                word(&input[9..]),
                word(&input[17..]),
            );
            let (payload, rest) = input[25..].split_at(usize::try_from(len).unwrap());
            input = rest;
            match kind {
                1 => {
                    arena.resize(payload.len() + 4096, 0);
                    arena[..128].fill(0);
                    assert_eq!(
                        device::gd_decode(&mut arena, payload, 0, false).unwrap(),
                        0,
                        "{path}, submission {a}"
                    );
                    dst.resize(payload.len(), 0);
                    dst.fill(0xa5);
                    assert_eq!(
                        device::gd_encode(&mut arena, &mut dst, 0, false).unwrap(),
                        0
                    );
                    assert_eq!(arena[2] as u64, len);
                    assert!(dst == payload, "{path}, submission {a}");
                    frames += 1;
                    commands += b;
                    bytes += len;
                }
                2 => {
                    let ok =
                        device::gd_contains(a.try_into().unwrap(), b.try_into().unwrap()).unwrap();
                    assert_eq!(payload, [u8::from(ok)]);
                    probes += 1;
                }
                3 => {
                    let [c, g, d, h]: [u64; 4] = payload
                        .chunks_exact(8)
                        .map(word)
                        .collect::<Vec<_>>()
                        .try_into()
                        .unwrap();
                    let ns = ticks::gm_convert_ticks(a, b, c, g, d, h).unwrap();
                    assert_eq!(
                        vectors.lines().nth(conversions).unwrap(),
                        format!("{a} {b} {c} {g} {d} {h} {ns}")
                    );
                    conversions += 1;
                }
                _ => panic!("unknown input kind {kind}"),
            }
        }
    }
    assert_eq!(conversions, 6);
    println!("{frames} {commands} {bytes} {probes} {conversions}");
}
