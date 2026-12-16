// Generate scalar data only. Label parsing, composition and Bootstring run in K.
use idna_adapter::{Adapter, RTL_MASK};
fn main() {
    let mapping = Adapter::new();
    let valid = |ch: char| {
        // K checks label position and direction after decoding A-labels.
        matches!(ch as u32, 0x621..=0x63a | 0x641..=0x64a |
            0x900..=0x903 | 0x93e..=0x94d | 0x955..=0x957 | 0x962..=0x963)
        || !mapping.is_mark(ch)
            && !mapping.bidi_class(ch).to_mask().intersects(RTL_MASK)
            && !matches!(ch as u32, 0x1100..=0x11ff | 0x200c | 0x200d | 0xfffd)
    };
    let mut rows: Vec<(u32, u32, u32)> = vec![];
    let mut expansions = Vec::<u32>::new();
    for i in 128..=0x10ffff {
        let Some(ch) = char::from_u32(i) else {
            continue;
        };
        let mut mapped = mapping.map_normalize([ch].into_iter());
        let v = match (mapped.next(), mapped.next()) {
            (None, None) => 0x110000,
            (Some(c), None) if valid(c) => c as u32,
            (Some(c), Some(d)) => {
                let seq: Vec<_> = [c, d].into_iter().chain(mapped).collect();
                if !seq
                    .iter()
                    .all(|&v| valid(v) && (!v.is_ascii() || v.is_ascii_alphanumeric() || v == '-'))
                {
                    continue;
                }
                let start = 0x120000 + expansions.len() as u32;
                expansions.push(seq.len() as u32);
                expansions.extend(seq.into_iter().map(|v| v as u32));
                start
            }
            _ => continue,
        };
        if let Some(row) = rows.last_mut() {
            if row.1 + 1 == i && row.2 + (i - row.0) == v {
                row.1 = i;
                continue;
            }
        }
        rows.push((i, i, v));
    }
    print!("const WEB_MODULES_IDNA_EXPAND: Slice[u8]=b\"");
    for n in expansions {
        for b in &n.to_le_bytes()[..3] {
            print!("\\x{b:02x}");
        }
    }
    println!("\"");
    for (name, entries) in [
        ("MAP", rows),
        ("COMPOSE", {
            let mut entries = vec![];
            for base in 'a'..='z' {
                for mark in 0x300..0x370 {
                    let mut result =
                        mapping.map_normalize([base, char::from_u32(mark).unwrap()].into_iter());
                    if let (Some(c), None) = (result.next(), result.next()) {
                        if valid(c) && c != base {
                            let key = (base as u32) * 4096 + mark;
                            entries.push((key, key, c as u32));
                        }
                    }
                }
            }
            entries
        }),
    ] {
        print!("const WEB_MODULES_IDNA_{name}: Slice[u8]=b\"");
        for (a, b, c) in entries {
            for word in [a, b, c] {
                for byte in &word.to_le_bytes()[..3] {
                    print!("\\x{byte:02x}");
                }
            }
        }
        println!("\"");
    }
}
