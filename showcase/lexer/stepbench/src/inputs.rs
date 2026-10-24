// @ref LLP 0002.003#36-benchmark-discipline — reference spans select real call sites, outside timing
use exact_lexer::{tokenize_all, TokenKind};
use lexer_common::{Token, MAX_INPUT};

#[derive(Clone, Copy, Debug)]
pub struct Site {
    pub p: usize,
    pub line: u32,
    pub line_start: usize,
    pub token: Token,
}

pub struct Set {
    pub name: &'static str,
    pub src: Vec<u8>,
    pub len: usize,
    pub sites: Vec<Site>,
    pub ident_bytes: usize,
    pub skipped_spaces: usize,
}

impl Set {
    fn new(name: &'static str, mut src: Vec<u8>, sites: Vec<Site>) -> Self {
        let len = src.len();
        assert!(len <= MAX_INPUT);
        let ident_bytes = sites
            .iter()
            .map(|s| (s.token.end - s.token.start) as usize)
            .sum();
        let skipped_spaces = sites.iter().map(|s| s.token.start as usize - s.p).sum();
        src.resize(len + 64, b'\n');
        Self {
            name,
            src,
            len,
            sites,
            ident_bytes,
            skipped_spaces,
        }
    }
}

pub fn prepare(src: Vec<u8>) -> Result<Vec<Set>, Box<dyn std::error::Error>> {
    if src.is_empty() || src.len() > MAX_INPUT {
        return Err("input must have 1..=16777214 bytes".into());
    }
    let text = std::str::from_utf8(&src)?;
    let tokens = tokenize_all(text).map_err(|e| format!("reference refused input: {e:?}"))?;
    let mut lines = vec![0];
    lines.extend(
        src.iter()
            .enumerate()
            .filter(|(_, b)| **b == b'\n')
            .map(|(p, _)| p + 1),
    );
    let mut sites = Vec::new();
    let mut vendor = 0;
    for token in tokens {
        if let TokenKind::Ident(ident) = token.kind {
            if ident.starts_with('-') {
                vendor += 1;
                continue;
            }
            let line_start = lines[token.line as usize - 1];
            let start = line_start + token.col as usize - 1;
            let end = line_start + token.end_col as usize - 1;
            assert_eq!(&src[start..end], ident.as_bytes());
            let mut p = start;
            while p > line_start && matches!(src[p - 1], b' ' | b'\t') {
                p -= 1;
            }
            sites.push(Site {
                p,
                line: token.line,
                line_start,
                token: Token {
                    start: start as u32,
                    end: end as u32,
                    line: token.line,
                    col_kind: (token.col << 8) | 1,
                },
            });
        }
    }
    eprintln!(
        "reference: {} eligible identifiers, {vendor} vendor identifiers excluded",
        sites.len()
    );
    let short = synthetic("short", &src, &sites, 1..=4);
    let long = synthetic("long", &src, &sites, 24..=64);
    let real = Set::new("realistic", src, sites);
    let sets = vec![real, short, long];
    if sets.iter().any(|s| s.sites.is_empty()) {
        return Err("each set needs at least one eligible corpus identifier".into());
    }
    Ok(sets)
}

fn synthetic(
    name: &'static str,
    src: &[u8],
    sites: &[Site],
    lengths: std::ops::RangeInclusive<usize>,
) -> Set {
    let mut bytes = Vec::new();
    let mut selected = Vec::new();
    for (ordinal, site) in sites.iter().enumerate() {
        let text = &src[site.token.start as usize..site.token.end as usize];
        // Cover every requested length without importing an unrelated alphabet.
        // Repetition/truncation is synthetic; occurrence order and seed text are real.
        let length = lengths.start() + ordinal % (lengths.end() - lengths.start() + 1);
        // Keep the synthetic buffer within the contract's input size: the
        // set stops at the first site that would not fit (never on the corpus).
        if bytes.len() + 3 + length + 1 > MAX_INPUT {
            break;
        }
        let p = bytes.len();
        let prefixes: [&[u8]; 4] = [b"", b" ", b"\t", b"  \t"];
        bytes.extend_from_slice(prefixes[selected.len() % 4]);
        let start = bytes.len();
        bytes.extend(text.iter().copied().cycle().take(length));
        let end = bytes.len();
        // A cut immediately after '-' would cease to be an identifier. Reuse
        // its seed's first letter/underscore so the selected length stays exact.
        if bytes[end - 1] == b'-' {
            bytes[end - 1] = text[0];
        }
        let line = selected.len() as u32 + 1;
        selected.push(Site {
            p,
            line,
            line_start: p,
            token: Token {
                start: start as u32,
                end: end as u32,
                line,
                col_kind: (((start - p + 1) as u32) << 8) | 1,
            },
        });
        bytes.push(b'\n');
    }
    Set::new(name, bytes, selected)
}

pub fn fingerprint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
    })
}
