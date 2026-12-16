use contract_syntax::Span;
use std::ops::Range;
#[cfg(not(adapted))]
include!("edit_private.rs");
#[cfg(adapted)]
include!("edit_projection.rs");
#[cfg(adapted)]
use crate::ses_bindings as k;

fn position(text: &str, at: usize) -> Span {
    let line = text[..at].matches('\n').count() as u32 + 1;
    let col = text[..at].rsplit('\n').next().unwrap().len() as u32 + 1;
    Span::point(line, col)
}

pub fn sample(text: &str, replacement: &str, start: usize, end: usize) {
    let begin = position(text, start);
    let last = position(text, end);
    let cut = byte_range(text, begin, last);
    let removed = removal_range(text, cut.clone());
    let lines = changed_lines(text, cut.clone(), replacement);
    let after = splice(text, cut.clone(), replacement);
    println!(
        "{}",
        serde_json::json!([
            "lines",
            text,
            replacement,
            begin.line,
            begin.col,
            last.line,
            last.end_col,
            cut.start,
            cut.end,
            line_start(text, start),
            removed.start,
            removed.end,
            lines,
            after
        ])
    );
}

fn headers() {
    for (text, line, col, end, source, last) in [
        (
            "component App\n  view\n    column // keep\n      text \"Child\"\n",
            3,
            5,
            11,
            0,
            3,
        ),
        ("column:\n  text \"abc\"\n", 1, 1, 7, 0, 1),
        ("column {\n  text \"abc\"\n}\n", 1, 1, 7, 0, 1),
        ("column { text \"abc\" }\n", 1, 1, 7, 0, 1),
        ("column: gap=8\n", 1, 1, 7, 0, 1),
        ("column\n  testId=\"é\"\n  gap=10\n", 1, 1, 7, 0, 3),
        ("column\n  testId=\"é\"\n  gap=10\n", 1, 1, 7, 0, 4),
        ("column\n  text \"é\"\n", 1, 1, 7, 0, 2),
        ("column testId=\"é\" // x\r\n", 1, 1, 7, 0, 1),
        ("column gap=10", 1, 1, 7, 0, 1),
        ("column\ntext \"Child\"\n", 1, 7, 7, 0, 1),
        ("column:\n  text \"Child\"\n", 1, 1, 7, 0, 2),
        ("column \":\"\n", 1, 1, 7, 0, 1),
        ("column \"{\"\n", 1, 1, 7, 0, 1),
        ("column \"::\"\n", 1, 1, 7, 0, 1),
        ("column:", 1, 1, 7, 0, 1),
        ("column\n", 1, 1, 7, 9, 1),
        ("column\n", 5, 1, 7, 0, 1),
        ("column\n", 1, 1, 1, 0, 1),
        ("", 1, 1, 1, 0, 1),
        ("column \"unterminated", 1, 1, 7, 0, 1),
        ("\tcolumn\n", 1, 2, 8, 0, 1),
    ] {
        let point = header_end(text, Span::at(line, col, end, source), last);
        let packed = point.map_or(0, |p| (u64::from(p.line) << 32) | u64::from(p.col));
        println!(
            "{}",
            serde_json::json!(["header", text, line, col, end, source, last, packed])
        );
    }
}

pub fn cases() {
    headers();
    for (text,target,replacement) in [
        ("component App\r\n  view\r\n    column testId=\"target\" gap=8.0\r\n      text \"A\"\r\n      text \"B\"\r\n","8.0","16.00"),
        ("component App\r\n  view\r\n    text \"é\" testId=\"target\" // comment\r\n"," //"," font-size=\"20px\" //"),
        ("a\n  prop=1  \r\nnext","prop=1",""),
        ("a\n\tprop=1\tother=2","prop=1","x\ny"),
        ("\u{3000}p\u{a0}\nq","p","x"),
        ("x\t \tp\ty","p",""),
        ("  p\u{a0}x","p","\n"),
        ("p","p",""),
        ("\np\nq\n","p\n","z\n"),
        ("a\n\nb\n","\n\n","\n\n\n"),
        ("a\0p\r\nq","p\r\nq","猫\0\n"),
        ("","", "a\n"),
        ("","", ""),
    ]{
        let at=text.find(target).unwrap();
        sample(text,replacement,at,at+target.len());
    }
    let mut seed = 0x5eed_u64;
    for _ in 0..32 {
        let (s, r, a, b) = random_case(&mut seed);
        sample(&s, &r, a, b);
    }
}

fn next(seed: &mut u64) -> usize {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed >> 19) as usize
}
fn piece(seed: &mut u64, n: usize) -> String {
    let mut s = String::new();
    for _ in 0..next(seed) % n {
        let value = next(seed);
        s.push(match value % 16 {
            0 | 1 | 2 => '\n',
            3 => '\r',
            4 => '\t',
            5 | 6 => ' ',
            7 => '\u{a0}',
            8 => '\u{2028}',
            9 => '\u{3000}',
            10 => '\0',
            11 => 'é',
            12 => '猫',
            13 => '🦊',
            _ => char::from_u32((value >> 5) as u32 % 0x110000).unwrap_or('x'),
        });
    }
    s
}
fn random_case(seed: &mut u64) -> (String, String, usize, usize) {
    let mut s = piece(seed, 12);
    let a = s.len();
    s += &piece(seed, 12);
    let b = s.len();
    s += &piece(seed, 12);
    (s, piece(seed, 12), a, b)
}

#[cfg(adapted)]
pub fn generated() {
    mod original {
        use super::{Range, Span};
        include!("edit_private.rs");
        pub fn probe(text: &str, replacement: &str, a: usize, b: usize) {
            let start = super::position(text, a);
            let end = super::position(text, b);
            let cut = byte_range(text, start, end);
            assert_eq!(
                super::byte_range(text, start, end),
                cut,
                "{text:?} {start:?} {end:?}"
            );
            assert_eq!(
                super::line_start(text, a),
                line_start(text, a),
                "{text:?} {a}"
            );
            assert_eq!(
                super::removal_range(text, cut.clone()),
                removal_range(text, cut.clone()),
                "{text:?} {cut:?}"
            );
            assert_eq!(
                super::splice(text, cut.clone(), replacement),
                splice(text, cut.clone(), replacement),
                "{text:?} {cut:?} {replacement:?}"
            );
            assert_eq!(
                super::changed_lines(text, cut.clone(), replacement),
                changed_lines(text, cut.clone(), replacement),
                "{text:?} {cut:?} {replacement:?}"
            );
        }
    }
    let mut seed = 0x40b8_7471_d3ef_u64;
    let mut bad = 0;
    let mut count = 0;
    let mut job = [0; 7];
    let mut dst = [0; 24];
    for i in 0..1_000_000 {
        let (s, r, a, b) = random_case(&mut seed);
        original::probe(&s, &r, a, b);
        job[0] = 0;
        assert_eq!(
            k::ses_edit_stage(s.as_bytes(), r.as_bytes(), true, &mut job).unwrap(),
            2,
            "{s:?} {r:?}"
        );
        job[0] = 12;
        assert_eq!(
            k::ses_edit_reply(12, 0, 0, 0, s.as_bytes(), r.as_bytes(), &mut job).unwrap(),
            if s == r { 13 } else { 17 },
            "{s:?} {r:?}"
        );
        let mut bytes = s.as_bytes().to_vec();
        bytes.push(i as u8);
        if std::str::from_utf8(&bytes).is_err() {
            let mut range = [0; 2];
            assert_eq!(k::ses_edit_offset(&bytes, 1, 1).unwrap(), -1, "{bytes:?}");
            assert_eq!(k::ses_edit_line_start(&bytes, 0).unwrap(), -1, "{bytes:?}");
            assert!(
                !k::ses_edit_removal(&bytes, 0, 0, &mut range).unwrap(),
                "{bytes:?}"
            );
            assert_eq!(
                k::ses_edit_changed_lines(&bytes, &[], 0, 0, &mut dst).unwrap(),
                -1,
                "{bytes:?}"
            );
            assert_eq!(
                k::ses_edit_splice(&bytes, &[], 0, 0, &mut dst).unwrap(),
                -1,
                "{bytes:?}"
            );
            job[0] = 0;
            assert_eq!(
                k::ses_edit_stage(&bytes, &[], false, &mut job).unwrap(),
                0,
                "{bytes:?}"
            );
            bad += 1;
        }
        count += 1;
    }
    let values = crate::component::generated_values();
    let spellings = crate::component::generated_spellings();
    let style_reads = crate::component::generated_styles();
    let publication = crate::publication::generated();
    let ranks = crate::component::rank_generated();
    let (headers, rejected) = crate::generate::compare();
    println!(
        "{}",
        serde_json::json!({"values":values,"spellings":spellings,"publication":publication,"ranks":ranks,"style_reads":style_reads,"iterations":count,"invalid_utf8":bad,"headers":headers,"instructions":headers,"compiler_diagnostics":headers,"input_diagnostics":headers,"names":headers,"invalid_instructions":rejected})
    );
}
