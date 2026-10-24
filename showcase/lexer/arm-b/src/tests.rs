//! [inferred] Differential checks collect every mismatch in one run.
use super::*;
use exact_lexer::{tokenize_all, TokenKind};
use std::path::{Path, PathBuf};
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}
fn paths(dir: PathBuf, extension: Option<&str>) -> Vec<PathBuf> {
    let mut p = std::fs::read_dir(dir)
        .unwrap()
        .map(|p| p.unwrap().path())
        .filter(|p| extension.is_none_or(|e| p.extension().is_some_and(|x| x == e)))
        .collect::<Vec<_>>();
    p.sort();
    p
}
unsafe fn test_entry(
    src: *const u8,
    n: usize,
    toks: *mut Token,
    cap: usize,
    refs: *mut Refusal,
) -> LexOut {
    if SCAN_ABLATION || cfg!(feature = "block-masks") {
        profile_lex(src, n, toks, cap, refs)
    } else {
        lex(src, n, toks, cap, refs)
    }
}
fn run(src: &str) -> (LexOut, Vec<Token>, Vec<Refusal>) {
    prepare_input(src.as_bytes());
    let padded = Padded::new(src.as_bytes());
    let guard = Token {
        start: u32::MAX,
        end: u32::MAX,
        line: u32::MAX,
        col_kind: u32::MAX,
    };
    let cap = token_bound(src.len());
    let mut toks = vec![guard; cap + 2];
    let rguard = Refusal {
        id: u32::MAX,
        line: u32::MAX,
        col: u32::MAX,
    };
    let mut refs = vec![rguard; 22];
    let out = unsafe {
        test_entry(
            padded.as_ptr(),
            src.len(),
            toks.as_mut_ptr().add(1),
            cap,
            refs.as_mut_ptr().add(1),
        )
    };
    assert_eq!((toks[0], toks[cap + 1]), (guard, guard));
    assert_eq!((refs[0], refs[21]), (rguard, rguard));
    assert!(out.ntok <= cap && out.nref <= 20 && out.consumed <= src.len());
    (
        out,
        toks[1..1 + out.ntok].to_vec(),
        refs[1..1 + out.nref].to_vec(),
    )
}
fn compare(src: &str) -> Result<(), String> {
    let (out, toks, refs) = run(src);
    let mut starts = vec![0usize];
    for (p, b) in src.bytes().enumerate() {
        if b == b'\n' {
            starts.push(p + 1);
        }
    }
    let lines = src.lines().count();
    let offset = |line: u32, col: u32| -> usize {
        if line as usize > lines {
            src.len()
        } else {
            starts[line as usize - 1] + col as usize - 1
        }
    };
    match tokenize_all(src) {
        Ok(expected) => {
            if out.nref != 0 {
                return Err(format!("unexpected refusals: {refs:?}"));
            }
            let expected: Vec<_> = expected
                .iter()
                .map(|t| {
                    let start = offset(t.line, t.col);
                    let end = start + (t.end_col - t.col) as usize;
                    let kind = match &t.kind {
                        TokenKind::Ident(_) => 1,
                        TokenKind::Number(_) => 2,
                        TokenKind::Str(_) => {
                            if src.as_bytes()[start] == b'#' {
                                5
                            } else {
                                3
                            }
                        }
                        TokenKind::Template(_) => 4,
                        TokenKind::Newline => 6,
                        TokenKind::Indent => 7,
                        TokenKind::Dedent => 8,
                        TokenKind::Eof => 9,
                        TokenKind::Punct(s) => {
                            [
                                "==", "!=", "<=", ">=", "&&", "||", "=>", "(", ")", "{", "}", "[",
                                "]", ",", ":", "?", ".", "=", "+", "-", "*", "/", "%", "<", ">",
                                "!",
                            ]
                            .iter()
                            .position(|p| p == s)
                            .unwrap() as u32
                                + 16
                        }
                    };
                    Token {
                        start: start as u32,
                        end: end as u32,
                        line: t.line,
                        col_kind: t.col << 8 | kind,
                    }
                })
                .collect();
            if toks != expected {
                let at = toks
                    .iter()
                    .zip(&expected)
                    .position(|(a, b)| a != b)
                    .unwrap_or(toks.len().min(expected.len()));
                return Err(format!(
                    "token {at}: got {:?}, expected {:?}; lengths {} / {}",
                    toks.get(at),
                    expected.get(at),
                    toks.len(),
                    expected.len()
                ));
            }
        }
        Err(expected) => {
            let expected: Vec<_> = expected
                .iter()
                .map(|r| Refusal {
                    id: [
                        "syntax-tab-indent",
                        "syntax-bad-dedent",
                        "syntax-bad-number",
                        "syntax-bad-escape",
                        "syntax-unterminated-string",
                        "syntax-unterminated-template",
                        "syntax-unexpected-char",
                    ]
                    .iter()
                    .position(|id| *id == r.id)
                    .unwrap() as u32
                        + 1,
                    line: r.line,
                    col: r.col,
                })
                .collect();
            if refs != expected {
                return Err(format!("refusals got {refs:?}, expected {expected:?}"));
            }
        }
    }
    let consumed = if refs.len() == 20 {
        src.split_inclusive('\n')
            .take(refs.last().unwrap().line as usize)
            .map(str::len)
            .sum()
    } else {
        src.len()
    };
    if out.consumed != consumed {
        return Err(format!("consumed {} != {consumed}", out.consumed));
    }
    Ok(())
}
fn check(label: &str, text: &str, failures: &mut Vec<String>) {
    if let Err(e) = compare(text) {
        failures.push(format!(
            "{label}: {e}\ninput={:?}",
            &text[..text.floor_char_boundary(512)]
        ));
    }
}
#[test]
fn goldens() {
    unsafe fn prepared_lex(
        src: *const u8,
        n: usize,
        toks: *mut Token,
        cap: usize,
        refs: *mut Refusal,
    ) -> LexOut {
        prepare_input(std::slice::from_raw_parts(src, n));
        test_entry(src, n, toks, cap, refs)
    }
    assert_eq!(
        check_goldens(prepared_lex, root().join("ladder/02-lexer/fixtures")).unwrap(),
        32
    );
    println!("check_goldens: 23 public + 9 withheld, byte-identical");
}
#[test]
fn dev_identity() {
    let mut failures = Vec::new();
    let paths = paths(root().join("showcase/lexer/bench/raw/dev"), None);
    for path in &paths {
        check(
            &path.display().to_string(),
            &std::fs::read_to_string(path).unwrap(),
            &mut failures,
        );
    }
    println!(
        "dev identity: {} files, {} mismatches",
        paths.len(),
        failures.len()
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
struct Rng(u64);

#[test]
fn classifier_checksum() {
    let bytes: Vec<_> = (0..=255).cycle().take(1024).collect();
    for n in 0..=bytes.len() {
        // [inferred] This helper checks bytes independently of UTF-8 parsing.
        let mut padded = bytes[..n].to_vec();
        padded.resize(n + 64, b'\n');
        let scalar: usize = bytes[..n]
            .iter()
            .map(|&b| {
                usize::from(b.is_ascii_alphanumeric() || b == b'_')
                    | (usize::from(b.is_ascii_digit()) << 1)
                    | (usize::from(matches!(b, b' ' | b'\t')) << 2)
                    | (usize::from(matches!(b, b'"' | b'`')) << 3)
                    | (usize::from(b == b'\n') << 4)
                    | (usize::from(b"(){}[],:?.=+-*/%<>!&|".contains(&b)) << 5)
            })
            .sum();
        assert_eq!(
            unsafe { scan::classify(padded.as_ptr(), n) },
            scalar,
            "length {n}"
        );
    }
}

impl Rng {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize
    }
    fn below(&mut self, n: usize) -> usize {
        self.next() % n
    }
}
#[test]
fn randomized_and_boundaries() {
    let mut failures = Vec::new();
    let mut seeds = Vec::new();
    for split in ["public", "withheld"] {
        for path in paths(
            root().join(format!("ladder/02-lexer/fixtures/{split}")),
            Some("exact"),
        ) {
            seeds.push(std::fs::read_to_string(path).unwrap());
        }
    }
    for path in paths(root().join("showcase/lexer/bench/raw/dev"), None) {
        seeds.push(std::fs::read_to_string(path).unwrap());
    }
    let insertions = [
        "\t",
        "[",
        "]",
        "{",
        "}",
        "(",
        ")",
        "\"",
        "`",
        "#",
        "//",
        "\n",
        "\\q",
        "1e999",
        "\r\n",
        "\u{a0}",
        "\u{2003}",
        "\u{85}",
        "é",
        "😀",
        "-webkit-x=",
        "font-size",
        "    ",
        "\u{b}",
    ];
    let mut rng = Rng(0x6172_6d62_5330_2026);
    let mut checked = 0;
    for i in 0..20_000 {
        let seed = &seeds[rng.below(seeds.len())];
        let begin = seed.floor_char_boundary(rng.below(seed.len() + 1));
        let end = seed.floor_char_boundary((begin + rng.below(2049)).min(seed.len()));
        let mut text = seed[begin..end].to_owned();
        for _ in 0..1 + rng.below(8) {
            let at = text.floor_char_boundary(rng.below(text.len() + 1));
            if rng.below(4) == 0 && at < text.len() {
                let end = text.ceil_char_boundary((at + 1 + rng.below(16)).min(text.len()));
                text.replace_range(at..end, "");
            } else {
                text.insert_str(at, insertions[rng.below(insertions.len())]);
            }
        }
        check(&format!("random {i}"), &text, &mut failures);
        checked += 1;
    }
    for p in 0..=128 {
        for suffix in [
            "\t@",
            "[\"\\q\"]",
            "#12",
            "1e999",
            "`x${`y${x}`}z`",
            "\"\\",
            "-webkit-x = 1",
            "x-1",
            "\"é\"\u{2003}",
        ] {
            let text = format!(
                "{} {suffix}\n{}",
                "x".repeat(p),
                "@\na = [ @\n\tq\n".repeat(24)
            );
            check(&format!("boundary {p}/{suffix}"), &text, &mut failures);
            checked += 1;
        }
    }
    for depth in [1, 2, 16, 64, 256, 512] {
        let mut text = String::new();
        for d in 0..depth {
            text.push_str(&format!("{}x=1\n", " ".repeat(d)));
        }
        for d in (0..depth).rev() {
            text.push_str(&format!("{}x=1\n", " ".repeat(d)));
        }
        for suffix in ["", "@\n\tbad\n", "      x\n   y\n"] {
            check(
                "deep indentation",
                &format!("{text}{suffix}"),
                &mut failures,
            );
            checked += 1;
        }
    }
    for text in [
        "a".repeat(65536),
        " ".repeat(65536) + "x",
        "\"".to_owned() + &"a".repeat(65536) + "\"",
        "9".repeat(65536) + "e-99999",
        "`".repeat(65536),
        "`x${".repeat(4096),
    ] {
        check("long line/template", &text, &mut failures);
        checked += 1;
    }
    let alphabet = b" a\n\t()@\"#";
    for len in 0..=5u32 {
        for mut index in 0..alphabet.len().pow(len) {
            let mut text = vec![0; len as usize];
            for b in &mut text {
                *b = alphabet[index % alphabet.len()];
                index /= alphabet.len();
            }
            check(
                "exhaustive",
                std::str::from_utf8(&text).unwrap(),
                &mut failures,
            );
            checked += 1;
        }
    }
    println!(
        "random/boundary/exhaustive: {checked} cases, {} mismatches, seed=0x61726d6253302026",
        failures.len()
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

struct TrackingAllocator;
thread_local! { static ALLOCS: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) }; }
unsafe impl std::alloc::GlobalAlloc for TrackingAllocator {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        let _ = ALLOCS.try_with(|n| {
            if let Some(count) = n.get() {
                n.set(Some(count + 1));
            }
        });
        std::alloc::System.alloc(layout)
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: std::alloc::Layout) {
        std::alloc::System.dealloc(p, layout)
    }
    unsafe fn realloc(&self, p: *mut u8, layout: std::alloc::Layout, size: usize) -> *mut u8 {
        let _ = ALLOCS.try_with(|n| {
            if let Some(count) = n.get() {
                n.set(Some(count + 1));
            }
        });
        std::alloc::System.realloc(p, layout, size)
    }
}
#[global_allocator]
static ALLOCATOR: TrackingAllocator = TrackingAllocator;
#[test]
fn no_allocation_inside_lex() {
    let fixtures = root().join("ladder/02-lexer/fixtures");
    let mut inputs = Vec::new();
    for split in ["public", "withheld"] {
        for path in paths(fixtures.join(split), Some("exact")) {
            inputs.push(std::fs::read(path).unwrap());
        }
    }
    inputs.push(std::fs::read(root().join("showcase/lexer/bench/raw/dev-accepted.cat")).unwrap());
    for path in paths(root().join("showcase/lexer/bench/raw/dev"), None) {
        inputs.push(std::fs::read(path).unwrap());
    }
    for src in &inputs {
        prepare_input(src);
        let padded = Padded::new(src);
        let mut toks = vec![Token::default(); token_bound(src.len())];
        let mut refs = [Refusal::default(); 20];
        ALLOCS.with(|n| n.set(Some(0)));
        let result = unsafe {
            test_entry(
                padded.as_ptr(),
                src.len(),
                toks.as_mut_ptr(),
                toks.len(),
                refs.as_mut_ptr(),
            )
        };
        let allocs = ALLOCS.with(|n| n.replace(None).unwrap());
        std::hint::black_box(result);
        assert_eq!(allocs, 0);
    }
    println!(
        "no-allocation: {} inputs, zero alloc/realloc calls inside lex",
        inputs.len()
    );
}

#[cfg(target_os = "macos")]
#[test]
fn padding_ends_at_guard_page() {
    use std::ffi::c_void;
    unsafe extern "C" {
        fn getpagesize() -> i32;
        fn mmap(
            addr: *mut c_void,
            len: usize,
            prot: i32,
            flags: i32,
            fd: i32,
            offset: i64,
        ) -> *mut c_void;
        fn mprotect(addr: *mut c_void, len: usize, prot: i32) -> i32;
        fn munmap(addr: *mut c_void, len: usize) -> i32;
    }
    // [inferred] Darwin's MAP_PRIVATE|MAP_ANON. The third page forbids every
    // read beyond the contract's 64 padding bytes, at every vector alignment.
    unsafe {
        let page = getpagesize() as usize;
        let base = mmap(std::ptr::null_mut(), page * 3, 3, 0x1002, -1, 0);
        assert_ne!(base as usize, usize::MAX);
        assert_eq!(mprotect(base.cast::<u8>().add(page * 2).cast(), page, 0), 0);
        let mut checked = 0;
        for n in 0..=256 {
            for tail in ["x", " ", "\t", "\"", "\\", "`", "#", "1e+", "-webkit-", "é"] {
                let mut bytes = vec![b'a'; n];
                bytes.extend_from_slice(tail.as_bytes());
                let src = base.cast::<u8>().add(page * 2 - bytes.len() - 64);
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), src, bytes.len());
                std::ptr::write_bytes(src.add(bytes.len()), b'\n', 64);
                prepare_input(&bytes);
                let mut toks = vec![Token::default(); token_bound(bytes.len())];
                let mut refs = [Refusal::default(); 20];
                std::hint::black_box(lex(
                    src,
                    bytes.len(),
                    toks.as_mut_ptr(),
                    toks.len(),
                    refs.as_mut_ptr(),
                ));
                checked += 1;
            }
        }
        assert_eq!(munmap(base, page * 3), 0);
        println!("padding guard page: {checked} inputs without out-of-contract reads");
    }
}

// [inferred] A fresh worker has no profile cache; the contract entry alone
// must handle empty input, indentation and nested templates without allocation.
#[test]
fn fresh_thread_entry_without_prepare() {
    std::thread::spawn(|| {
        for text in ["", "a\n b=1\n", "`x${`y${z}`}q`", "1 \"ok\"\n"] {
            let src = Padded::new(text.as_bytes());
            let mut toks = vec![Token::default(); token_bound(text.len())];
            let mut refs = [Refusal::default(); 20];
            ALLOCS.with(|n| n.set(Some(0)));
            let out = unsafe {
                lex(
                    src.as_ptr(),
                    text.len(),
                    toks.as_mut_ptr(),
                    toks.len(),
                    refs.as_mut_ptr(),
                )
            };
            let allocs = ALLOCS.with(|n| n.replace(None).unwrap());
            assert_eq!(allocs, 0);
            assert_eq!((out.nref, out.consumed), (0, text.len()));
            assert_eq!(toks[out.ntok - 1].col_kind & 255, 9);
        }
    })
    .join()
    .unwrap();
}
