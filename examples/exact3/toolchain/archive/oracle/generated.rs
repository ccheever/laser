use super::{digest_case, hex_case, json, mode_case, modes, path_case, Target};
pub fn run() {
    let seed = 0x746f6f6c7061636bu64;
    let mut state = seed;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let bits = modes();
    let alphabet = b"0123456789abcdefABCDEF./:\0\\_ xyz";
    let mut hits = [0; 12];
    let mut bytes = [0; 129];
    let mut lookup_state = seed;
    let mut table = std::collections::BTreeMap::new();
    let mut keys = Vec::new();
    let mut ends = Vec::new();
    for i in 0..1_000_000 {
        lookup_state = lookup_state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let names = super::ALLOWED_PARTS;
        keys.clear();
        ends.clear();
        table.clear();
        for j in 0..(lookup_state % 13) {
            let key = names[((lookup_state >> (4 * j + 4)) % 11) as usize];
            keys.extend_from_slice(key.as_bytes());
            ends.push(keys.len() as u32);
            table.insert(key, j as u32 + 1);
        }
        let query = names[((lookup_state >> 48) % 11) as usize];
        let slot = super::xtc::xtc_part_lookup(&keys, &ends, query.as_bytes()).unwrap();
        assert_eq!(slot, table.get(query).copied().unwrap_or(0), "part index {i}");
        hits[11] += usize::from(slot != 0);
        let n = next() as usize % bytes.len();
        for byte in &mut bytes[..n] {
            *byte = next() as u8;
        }
        digest_case(&bytes[..n], false);
        hits[3] += 1;
        let choices = if i % 3 == 0 { 16 } else { alphabet.len() };
        for byte in &mut bytes[..n] {
            *byte = alphabet[*byte as usize % choices];
        }
        let s = std::str::from_utf8(&bytes[..n]).unwrap();
        hits[0] += path_case(s, false) as usize;
        hits[1] += hex_case(s, n + usize::from(i % 5 == 1), false) as usize;
        let suffix = ["", ".exe", ".EXe", ".ex", ".eax", "/eXe", ".exe/"][next() as usize % 7];
        hits[2] += mode_case(
            &format!("{s}{suffix}"),
            Target::ALL[next() as usize % 4].tag(),
            &bits[next() as usize % bits.len()],
            false,
        ) as usize;
        let pieces = [
            "b",
            "Z",
            "a",
            "B",
            "A",
            "_α",
            "é",
            "é",
            "😀",
            "éà",
            "ff",
            "ß",
            "ss",
            "z",
            "K",
            "CON",
            "?",
            "xx",
            "/",
            "x.y",
            "x",
            "NUL",
            "ı",
            "I",
            "Z.",
            "🚀",
            "c",
            "/",
            ".complete.json",
            "foo",
            "bin",
            "exact-",
        ];
        let mut pick = || pieces[next() as usize % pieces.len()];
        let (a, b, c, d) = (pick(), pick(), pick(), pick());
        let path = format!("{a}/{b}");
        let other = format!("{c}/{d}");
        let mix = &[a, b, c, &path, &other];
        let start = next() as usize % 4;
        hits[4] += super::windows_case(&mix[start..], false) as usize;
        hits[5] += super::manifest::random(&mut next) as usize;
        hits[6] += super::transaction::random(&mut next) as usize;
        hits[7] += super::bootstrap::random(&mut next) as usize;
        hits[8] += super::pin::random(&mut next) as usize;
        super::tar_cases::random(&mut next);
        hits[9] += 1;
        super::wire::random(
            u64::from_le_bytes(bytes[..8].try_into().unwrap()) ^ (i as u64).rotate_right(5),
            s,
            &path,
            &other,
        );
        hits[10] += 1;
    }
    for (kind, ok) in [
        "path",
        "hex",
        "mode",
        "digest",
        "windows",
        "manifest",
        "participants",
        "bootstrap",
        "pin",
        "tar",
        "wire",
        "part_index",
    ]
    .into_iter()
    .zip(hits)
    {
        assert!(ok > 0 && (matches!(kind, "digest" | "tar" | "wire") || ok < 1_000_000));
        println!(
            "{}",
            json!({"kind":kind,"seed":seed,"ok":ok,"refused":1_000_000-ok})
        );
    }
}
