// Included after the unmodified private log module in the oracle.
pub fn windows() {
    use crate::{codecs, journal::Files};
    for (i, extent) in [8192, 300_000, 900_000].into_iter().enumerate() {
        let mut files = Files {
            slots: [Some(vec![0; extent]), None],
            ..Default::default()
        };
        let mut input = Reader {
            files: &mut files,
            file: 0,
            extent: extent as u64,
            padding_valid: true,
            base: 0,
            held: 0,
            bytes: Vec::new(),
            wide: None,
            rows: Rows::default(),
        };
        codecs::case("window", i);
        println!("\tvar s: FixedArray[u64, 43]=fixed_new()\n\ts[14]={extent}");
        for (keep, to) in [
            (4096, 4097),
            (4096, 8000),
            (8192, 266_300),
            (270_000, 799_000),
            (4096, 909_000),
        ] {
            let before = input.files.calls.len();
            let found = input.hold(keep, to).unwrap();
            let changed = input.files.calls.len() > before;
            let op = if changed {
                1
            } else if found {
                0
            } else {
                101
            };
            println!("\tif sw_replay_hold(edit s: s.as_mut_slice(), keep: {keep}, to: {to})!={op}: return false");
            println!(
                "\tif s[7]!={} or s[8]!={} or s[9]!={}: return false",
                input.base,
                input.held,
                input.bytes.len()
            );
            if changed {
                let at = input.files.offsets.last().unwrap();
                println!(
                    "\tif s[12]!={at} or s[13]!={}: return false",
                    input.files.calls.last().unwrap().2
                );
                println!("\tif s[11]!={}: return false", at - input.base);
            }
        }
        println!("\treturn true");
    }
}
