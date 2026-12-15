use crate::{k, random};
pub fn run(record: bool) {
    let mut seed = 0x168e3af46;
    let cases = [
        "", "x", "a/b", "c\\x", "\0", "\n", "🌧", "\"", "\t", "Å", "/a/z",
    ];
    let mut count = 0;
    for i in 0..if record { 192 } else { 1_000_000 } {
        let role = if i % 2 == 0 { 3 } else { 4 };
        let [ty, key, f, file, raw, canonical] =
            std::array::from_fn(|_| cases[random(&mut seed) % cases.len()]);
        let index = if i % 3 == 0 {
            -1
        } else {
            (random(&mut seed) as u32) as i64
        };
        let parent = format!("{ty}/{key}");
        let path = if index < 0 {
            format!("{parent}/{f}")
        } else {
            format!("{parent}/{index}")
        };
        let present = i % 7 != 0;
        let first = i % 5 < 3;
        let identity = [if role == 3 { "table" } else { "look" }, ty, key]
            .map(crate::q)
            .join(",");
        let row = crate::project_row(&path, &identity, file, present.then_some(raw), canonical);
        let expected = format!("{}{row}", if first { "[" } else { "," });
        let mut buf = [0u8; 512];
        let size = k::st_subpath(parent.as_bytes(), f.as_bytes(), index, &mut buf).unwrap();
        assert_eq!(
            &buf[..size as usize],
            path.as_bytes(),
            "{parent:?} {f:?} {index}"
        );
        let n = k::st_projection(
            path.as_bytes(),
            role,
            ty.as_bytes(),
            key.as_bytes(),
            file.as_bytes(),
            raw.as_bytes(),
            canonical.as_bytes(),
            present,
            first,
            false,
            &mut buf,
        )
        .unwrap();
        assert_eq!(n, expected.len() as i64, "{path:?} {raw:?} {canonical:?}");
        assert_eq!(
            &buf[..n as usize],
            expected.as_bytes(),
            "{path:?} {raw:?} {canonical:?}"
        );
        if record {
            let mut data = vec![role as u8, present as u8, first as u8];
            data.extend(index.to_le_bytes());
            for s in [
                parent.as_str(),
                f,
                path.as_str(),
                ty,
                key,
                file,
                raw,
                canonical,
                expected.as_str(),
            ] {
                data.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
                data.extend(s.as_bytes());
            }
            for b in data {
                print!("{b:02x}")
            }
            println!();
        }
        count += 1
    }
    if !record {
        println!("{count}")
    }
}
