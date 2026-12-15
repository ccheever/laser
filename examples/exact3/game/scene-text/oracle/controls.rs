use crate::{k, random};
pub fn run(record: bool) {
    let mut seed = 85670741;
    let labels = ["a", "b", "\0", "🧩", "\n", "a\\b", "a\"b", "", "A"];
    let mut count = 0;
    for i in 0..if record { 144 } else { 1_000_000 } {
        let [name, ty, unit, value, written] =
            std::array::from_fn(|_| labels[random(&mut seed) % labels.len()]);
        let flags = i % 8;
        let effective = (flags & 1 != 0).then_some(value);
        let raw = (flags & 2 != 0).then_some(written);
        let source = flags & 4 != 0;
        let variants = if i % 2 == 0 { "" } else { "\"on\",\"off\"" };
        let children = if i % 3 == 0 { "" } else { "{}" };
        let shape = "{\"kind\":\"u32\"}";
        let hints = "{}";
        let expected = crate::control(
            name, ty, unit, variants, effective, raw, source, shape, children, hints,
        );
        let mut pool = vec![];
        let mut ends = vec![];
        for s in [
            name, ty, unit, variants, value, written, shape, children, hints,
        ] {
            pool.extend_from_slice(s.as_bytes());
            ends.push(u32::try_from(pool.len()).unwrap())
        }
        let mut buf = [0; 512];
        let n = k::st_control(
            &pool,
            &ends,
            effective.is_some(),
            raw.is_some(),
            source,
            &mut buf,
        )
        .unwrap();
        assert_eq!(&buf[..n as usize], expected.as_bytes(), "{flags} {pool:?}");
        let kind = [16, 18, 10][i as usize % 3];
        let index = (i % 5) as u32;
        let got = k::st_member(
            kind,
            index,
            3,
            &pool[..ends[2] as usize],
            &ends[..3],
            written.as_bytes(),
        )
        .unwrap();
        let want = match kind {
            16 if index < 3 => index,
            18 => [name, ty, unit]
                .iter()
                .position(|&s| s == written)
                .map_or(u32::MAX, |i| i as u32),
            _ => u32::MAX,
        };
        assert_eq!(want, got, "{kind} {index} {pool:?}");
        if record {
            let mut data = vec![flags as u8, kind as u8, index as u8];
            data.extend(want.to_le_bytes());
            for end in ends {
                data.extend(end.to_le_bytes())
            }
            data.extend(pool);
            data.extend(u32::try_from(expected.len()).unwrap().to_le_bytes());
            data.extend(expected.bytes());
            for b in data {
                print!("{b:02x}")
            }
            println!()
        }
        count += 1
    }
    if !record {
        println!("{count}")
    }
}
