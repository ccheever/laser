// Differential of the two flat lists, including opaque byte payloads outside
// the Rust String domain. Emit a small prefix for the three arms and Wasm.
use std::collections::BTreeMap;
use web_bindings_adapter as k;

fn row(dst: &mut Vec<u8>, id: u32, text: &[u8]) {
    dst.extend(id.to_le_bytes());
    span(dst, text);
}

fn span(dst: &mut Vec<u8>, bytes: &[u8]) {
    dst.extend((bytes.len() as u32).to_le_bytes());
    dst.extend(bytes);
}

fn map(items: &BTreeMap<Vec<u8>, Vec<u8>>) -> Vec<u8> {
    let mut out = Vec::new();
    for (name, value) in items {
        span(&mut out, name);
        span(&mut out, value);
    }
    out
}

fn main() {
    let n = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let mut x = 0xd8c5_040a_da33_fa75u64;
    let mut counts = [0usize; 4];
    for i in 0..n {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let mut text = x.to_le_bytes()[..i % 9].to_vec();
        if i % 7 == 0 {
            text.extend("🎨\n\0".as_bytes());
        }
        if i % 8192 == 8191 {
            text.resize(65536, i as u8);
        }
        let style = [0, 63, 64, 65535, x as u16 as u32][i % 5];
        let site = if i % 3 == 0 { u32::MAX } else { x as u32 };
        let writes = [1, 2, 33, 64, 5, 30, 45, 64][i % 8];
        let mut prior = Vec::new();
        let mut old = vec![];
        let mut tokens = BTreeMap::new();
        let statics = if i < 24 {
            i / 8
        } else {
            (x >> 28) as usize % 5
        };
        for j in 0..statics {
            row(&mut prior, 65536, &[j as u8]);
            old.extend([j as u32 + 1, j as u32]);
            tokens.insert(vec![b'b' + j as u8], vec![42]);
        }
        if i % 3 != 1 {
            row(&mut prior, 7, b"v.t");
        }
        if i % 2 == 1 {
            row(&mut prior, 65537, b"old");
        }
        let name = [b"b".as_slice(), b"", b"a", b"z", &x.to_le_bytes()][i % 5].to_vec();
        let mut src = map(&tokens);
        tokens.insert(name.clone(), text.clone());
        let token = map(&tokens);
        let mut expected = prior.clone();
        let mut pairs = old.clone();
        if writes == 64 {
            row(&mut expected, 65537, &text);
        }
        if writes & 32 != 0 {
            pairs.extend([site, statics as u32]);
        }
        row(
            &mut expected,
            if writes & 2 != 0 { style } else { 65536 },
            &text,
        );
        let mut out = vec![0; expected.len()];
        let mut paint = vec![0; pairs.len()];
        let mut dst = vec![0; token.len()];
        let invalid = i >= 24 && x & 7 == 0;
        if invalid {
            prior.extend([i as u8]);
            src.extend([i as u8]);
        }
        let rc = k::web_bindings_style_publish(
            writes, style, site, &prior, &text, &old, &mut paint, &mut out,
        )
        .unwrap();
        let count = k::web_bindings_style_token(&src, &name, &text, &mut dst).unwrap();
        assert_eq!(
            rc,
            if invalid {
                -2
            } else {
                ((pairs.len() as i64 / 2) << 32) + expected.len() as i64
            },
            "{i} {prior:?} {text:?}"
        );
        assert_eq!(
            count,
            if invalid { -2 } else { token.len() as i64 },
            "{i} {src:?} {name:?} {text:?}"
        );
        if !invalid {
            assert_eq!(paint, pairs, "{i} {old:?} {site}");
            assert_eq!(out, expected, "{i} {prior:?} {text:?}");
            assert_eq!(dst, token, "{i} {src:?} {name:?} {text:?}");
        }
        counts[invalid as usize] += 1;
        counts[2 + invalid as usize] += 1;
        if i < 24 {
            println!("[31,[{writes},{style},{site}],[{prior:?},{text:?},{old:?}],[{src:?},{name:?}],[{expected:?},{pairs:?},{token:?}]]");
        }
    }
    eprintln!("{counts:?}");
}
