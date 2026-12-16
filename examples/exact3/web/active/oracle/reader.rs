#[path = "live_reader.rs"]
mod reader;
fn main() {
    if std::env::args().len() > 1 {
        return parse();
    }
    let mut old = 0;
    let mut seed = 1247u32;
    for n in [0, 1, 16383, 16384, 16385, u32::MAX, 2, 5, 5, 0]
        .into_iter()
        .chain((0..10).map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed % 18000
        }))
    {
        let p = reader::prepare(n as usize);
        if p.is_null() {
            println!("{old} {n} -1");
        } else {
            let bytes = unsafe { std::slice::from_raw_parts_mut(p, n as usize) };
            assert!(bytes
                .iter()
                .enumerate()
                .all(|(i, b)| *b == if i < old as usize { 7 } else { 0 }));
            bytes.fill(7);
            println!("{old} {n} {n}");
            old = n;
        }
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|c| format!("{c:02x}")).collect()
}
fn parse() {
    let mut texts = vec![vec![], vec![0xff], vec![0xc2], vec![0], vec![b'a'; 16384]];
    for line in [
        "hello",
        "*x*",
        "**å**",
        "a\n\nb",
        "~~gone~~",
        "[x](https://example.org)",
        "[](a)",
        "# Hello",
        "> quote",
        "• 你好",
        "🦀",
        "bare [",
        "![abc](a.png)",
        "<https://example.org>",
        "- [ ] item",
        "[bad](javascript:void)",
        "\r\n",
        "\u{1}",
    ] {
        texts.push(line.as_bytes().to_vec());
    }
    for n in [255, 256, 257, 512] {
        texts.push("**a** ".repeat(n).into_bytes());
    }
    let mut seed = 1016u32;
    let tokens = [
        "abc", "\r", "\n", "**", "~~", "_", "🌱", " ", "[", "(b)", "]", "> ", "# ", "---", "\t",
        "\u{0}",
    ];
    for _ in 0..64 {
        let mut line = String::new();
        for _ in 0..12 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            line.push_str(tokens[(seed >> 28) as usize]);
        }
        texts.push(line.into_bytes());
    }
    for (count, sample) in [
        (512, "**a** ".repeat(256)),
        (513, "___[^1]: n\n".repeat(256)),
        (511, "___[^1]: n\n".repeat(255)),
    ] {
        assert_eq!(exact_markdown::pieces(&sample).len(), count, "{count}");
        texts.push(sample.into_bytes());
    }
    texts.push(vec![b'\n'; 12000]);
    for text in texts {
        let ptr = reader::prepare(text.len());
        unsafe {
            std::ptr::copy_nonoverlapping(text.as_ptr(), ptr, text.len());
        }
        let p = reader::parse();
        let len = reader::size();
        let result = if p.is_null() {
            assert_eq!(len, 0);
            "-".to_owned()
        } else {
            hex(unsafe { std::slice::from_raw_parts(p, len) })
        };
        println!("{}:{}", hex(&text), result);
    }
}
