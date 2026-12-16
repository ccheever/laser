// Compare a preferred point, its fallback and repeated authored points
// against the Rust map's last text for the same Unix path.
#[derive(Clone, Copy, Debug)]
struct Span {
    line: u32,
    col: u32,
    end_col: u32,
}
struct Range {
    file: String,
    start: usize,
    end: usize,
    line: usize,
    column: usize,
}
include!("spans.rs");

fn source_ranges() {
    use std::{collections::BTreeMap, path::Path};
    let mut seed = 0x98bd71a08a5au64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as usize
    };
    let parts = ["", "\n", "\r\n", "𝄞", "é", "界", "\0", "a", "xyz", "\u{301}"];
    let columns = [0, 1, 2, 3, 4, 7, 15, u32::MAX-1, u32::MAX];
    let mut accepted = 0;
    let mut cases = 0;
    let mut text = String::new();
    let mut dst = [0; 40];
    let mut order = [0; 4];
    for i in 0..1_000_000 {
        text.clear();
        for _ in 0..next()%18 {
            text.push_str(parts[next()%parts.len()]);
        }
        let span = Span {
            line: [0, 1, 1, 2, 3, 5, u32::MAX][next()%7],
            col: columns[next()%columns.len()],
            end_col: columns[next()%columns.len()],
        };
        let name = Path::new("ui/a");
        let sources = BTreeMap::from([(name, "old"), (Path::new("ui/./a"), text.as_str())]);
        let source = sources[name];
        let want = span_byte_range(source, span)
            .map(|(lo, hi)| Range::in_text("", source, lo, hi));
        let mut record = Vec::new();
        if let Some(r) = want {
            accepted += 1;
            for value in [r.start, r.end, r.line, r.column] {
                record.extend((value as u32).to_le_bytes());
            }
        }
        let n = k::xcli_admit_span(text.as_bytes(), span.line, span.col, span.end_col, &mut dst).unwrap();
        assert_eq!(n, record.len() as i64, "{i} {text:?} {span:?}");
        assert_eq!(&dst[..n as usize], record, "{i} {text:?} {span:?}");
        let mut points = [u32::MAX; 16];
        for offset in [if i%3==0 {4} else {0}, 8] {
            points[offset..offset+4].copy_from_slice(&[0,span.line,span.col,span.end_col]);
        }
        let files = [0,4,0,3,4,6,3,text.len() as u32];
        let n = k::xcli_admit_ranges(i%4, b"ui/aui/./a", format!("old{text}").as_bytes(),
            &files, &points, &mut order, &mut dst).unwrap();
        if !record.is_empty() {
            record.splice(0..0, 0u32.to_le_bytes());
            if matches!(i%4, 1|2) { record.extend_from_within(..); }
        }
        assert_eq!(n, record.len() as i64, "{i} {text:?} {span:?}");
        assert_eq!(&dst[..n as usize], record, "{i} {text:?} {span:?}");
        cases += 1;
    }
    println!("{cases} {accepted}");
}
