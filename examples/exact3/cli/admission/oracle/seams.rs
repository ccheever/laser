#![allow(dead_code)]
mod k {
    include!(env!("XCLI_BINDINGS"));
}
mod stock {
    include!("stock.rs");
}
mod client {
    use super::k;
    include!("client.rs");
}

include!("source_ranges.rs");

fn main() {
    source_ranges();
    let mut seed = 0x4e13bf12d605u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize
    };
    let keys: Vec<_> = include_str!("guide_keys").lines().collect();
    let mut found = 0;
    let mut parsed = 0;
    let mut invalid = 0;
    let mut count = 0;
    let mut bytes = [0; 256];
    let mut line = String::new();

    let numbers = ["", "+", "-", "0", "+00", "4294967295", "4294967296",
        "18446744073709551615", "18446744073709551616", "９", "7\n", "00"];
    for i in 0..1_000_000 {
        let first = keys[next() % keys.len()];
        let second = keys[next() % keys.len()];
        let prefix = if i % 17 == 0 { "host.macos.node." } else { "host.ios.node." };
        line.clear();
        line.push_str(prefix);
        if i % 3 == 0 {
            line.push_str(&next().to_string());
        } else {
            line.push_str(numbers[next() % numbers.len()]);
        }
        line.push_str(if i % 9 == 0 { ".prop." } else { ".style." });
        line.push_str(&first[..next() % (first.len()+1)]);
        if i % 2 == 0 {
            line.push_str(second);
        }
        line.push(char::from(i as u8));
        if i % 37 == 0 {
            line.push_str("λ\n.style.💡");
        }
        if i % 65536 == 0 {
            line.push_str(&"a".repeat(65536));
        }
        if i % 23 == 0 {
            line.truncate(next() % prefix.len());
        }
        let expected = stock::host_style(&line);
        assert_eq!(client::host_style(&line), expected, "{i} {line:?}");
        parsed += usize::from(expected.is_some());
        let preview = i % 5 == 0;
        let hint = if preview {None} else {stock::format_refusal_guidance(&line).1};
        let actual = client::platform_guidance(&line, preview);
        assert_eq!(actual, hint, "{i} {line:?} {preview}");
        if let Some(h) = hint {
            found += 1;
            if i % 11 == 0 {
                let short = &mut bytes[..h.len()-1];
                assert_eq!(k::xcli_platform_guidance(false, line.as_bytes(), short).unwrap(), -1, "{i} {line:?}");
            }
        }
        // The Rust API accepts &str. Check the byte boundary separately.
        let mut raw = first.as_bytes().to_vec();
        raw.push(i as u8);
        if std::str::from_utf8(&raw).is_err() {
            assert_eq!(k::xcli_platform_guidance(false, &raw, &mut bytes).unwrap(), -2, "{i} {raw:?}");
            invalid += 1;
        }
        count += 1;
    }
    println!("{count} {parsed} {found} {invalid}");
}
