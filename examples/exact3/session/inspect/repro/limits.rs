// Supplementary ABI stress checks. No recursive Rust structures are built.
include!(concat!(env!("INSPECT_BUILD"), "/inspect.rs"));

fn main() {
    page_boundary();
    let depth = 100_000;
    let mut tags = vec![2u8; depth];
    tags.push(6);
    let mut order = vec![0; depth];
    assert_eq!(
        ffi::ses_inspect_visit(&tags, &mut order[..depth - 1]).unwrap(),
        -1
    );
    assert_eq!(
        ffi::ses_inspect_visit(&tags, &mut order).unwrap(),
        depth as i64
    );
    assert!(order
        .iter()
        .enumerate()
        .all(|(i, &n)| n as usize == depth - i - 1));

    // One style value, a chain of token bindings, platform default,
    // then empty name/link arrays for every pending binding.
    let mut src = vec![0; 16];
    src[0] = 1;
    src.extend(&tags);
    src.push(0);
    src.resize(src.len() + 8 * depth + 1, 0);
    let expected = b"node 0  = \n  platform default\n";
    let mut dst = vec![0; expected.len()];
    assert_eq!(
        ffi::ses_style_read(&src, &mut dst[..expected.len() - 1]).unwrap(),
        -1
    );
    assert_eq!(
        ffi::ses_style_read(&src, &mut dst).unwrap(),
        expected.len() as i64
    );
    assert_eq!(dst, expected);
    src.pop();
    assert_eq!(ffi::ses_style_read(&src, &mut dst).unwrap(), -2);

    let mut count = 0;
    for tag in 0..=u8::MAX {
        let result = ffi::ses_inspect_visit(&[tag], &mut order).unwrap();
        assert_eq!(
            result,
            if matches!(tag, 0 | 1 | 4 | 5 | 6) {
                0
            } else {
                -2
            },
            "{tag}"
        );
        count += 1;
    }
    let mut word = vec![b'a'; 1024 * 1024];
    let file = word.len();
    word.extend(b":4294967295:4294967295");
    let p = ffi::ses_lookup(&word).unwrap();
    assert_eq!(
        (p.kind, p.file as usize, p.line, p.col),
        (2, file, u32::MAX, u32::MAX)
    );
    word.push(b'0');
    assert_eq!(ffi::ses_provenance(&word).unwrap().kind, 0);
    println!(
        "{} nested tokens, {} discriminants, {} file bytes",
        order.len(),
        count,
        file
    );
}

// A single JSON string longer than a u32 slice. Consume each output
// page immediately, so the probe needs only two pages of storage.
use ffi as k;
#[path = "../oracle/adapter/parts.rs"]
#[allow(dead_code)]
mod parts;

fn page_boundary() {
    let mut cursor = k::SesInspectJson {
        depth: 0,
        quoted: false,
        escape: false,
        previous: 0,
    };
    let mut output = vec![0; parts::PAGE];
    let payload = vec![b'z'; parts::PAGE];
    let mut total = 0u64;
    let mut check = |text: &[u8], following: u8, last: bool| {
        let n = k::ses_inspect_pretty_page(text, following, last, false, &mut cursor, &mut output)
            .unwrap();
        assert_eq!(n, text.len() as i64);
        assert_eq!(&output[..text.len()], text);
        total += n as u64;
    };
    check(b"\"", b'z', false);
    let pages = (1u64 << 32) / parts::PAGE as u64;
    for i in 0..pages {
        check(&payload, if i + 1 == pages { b'"' } else { b'z' }, false);
    }
    check(b"\"", 0, true);
    assert_eq!(total, (1u64 << 32) + 2);
    assert!(!cursor.quoted && !cursor.escape && cursor.depth == 0);

    // The infallible CLI formatters expose a diagnostic, never the
    // incomplete output written before a trap.
    let text = parts::text(["x"], |_, dst| {
        dst[0] = b'?';
        Err(k::LaserError::BoundsTrap)
    });
    assert_eq!(text, "inspection binding: BoundsTrap");
    println!("{total} bytes in one paged string, injected BoundsTrap reported");
}
