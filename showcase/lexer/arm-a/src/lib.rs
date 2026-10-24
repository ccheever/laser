//! [inferred] Arm (a): minimally adapted ladder/02-lexer/rust lexer.
use lexer_common::{LexOut, Refusal, Token};
use std::mem::MaybeUninit;
use std::ops::{Deref, DerefMut};

fn token(kind: u8, line: u32, offset: usize, start: usize, end: usize) -> Token {
    Token {
        start: (offset + start) as u32,
        end: (offset + end) as u32,
        line,
        col_kind: ((start as u32 + 1) << 8) | u32::from(kind),
    }
}

struct Output {
    ptr: *mut Token,
    cap: usize,
    len: usize,
    last: Option<Token>,
    enabled: bool,
}
impl Output {
    unsafe fn push(&mut self, t: Token) {
        self.last = Some(t);
        if self.enabled {
            assert!(self.len < self.cap, "contract token bound");
            self.ptr.add(self.len).write(t);
            self.len += 1;
        }
    }
}

// [inferred] CONTRACT.md derives at most 5792 non-root indentation levels.
// @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — bounded stack, no allocator
struct Levels {
    entries: [MaybeUninit<Level>; 5793],
    len: usize,
}
impl Levels {
    fn new() -> Self {
        Self {
            entries: [MaybeUninit::uninit(); 5793],
            len: 0,
        }
    }
    fn push(&mut self, level: Level) {
        self.entries[self.len].write(level);
        self.len += 1;
    }
    fn pop(&mut self) -> Option<Level> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        Some(unsafe { self.entries[self.len].assume_init() })
    }
    fn clone_from(&mut self, other: &Self) {
        self.entries[..other.len].copy_from_slice(&other.entries[..other.len]);
        self.len = other.len;
    }
}
impl Deref for Levels {
    type Target = [Level];
    fn deref(&self) -> &[Level] {
        unsafe { std::slice::from_raw_parts(self.entries.as_ptr().cast(), self.len) }
    }
}
impl DerefMut for Levels {
    fn deref_mut(&mut self) -> &mut [Level] {
        unsafe { std::slice::from_raw_parts_mut(self.entries.as_mut_ptr().cast(), self.len) }
    }
}

// [inferred] Nested-template frames borrow unused output records, overwriting
// only scratch until scan returns. CONTRACT.md bounds the required capacity.
struct Frames {
    ptr: *mut Token,
    len: usize,
    cap: usize,
}
impl Frames {
    unsafe fn push(&mut self, depth: u32) {
        assert!(self.len < self.cap, "contract template scratch bound");
        self.ptr.add(self.len).write(Token {
            start: depth,
            ..Token::default()
        });
        self.len += 1;
    }
    fn pop(&mut self) {
        self.len -= 1;
    }
    fn is_empty(&self) -> bool {
        self.len == 0
    }
    unsafe fn top(&self) -> Option<u32> {
        if self.len == 0 {
            None
        } else {
            Some((*self.ptr.add(self.len - 1)).start)
        }
    }
    unsafe fn set_top(&mut self, depth: u32) {
        (*self.ptr.add(self.len - 1)).start = depth;
    }
}

fn ident_end(bytes: &[u8], mut pos: usize) -> usize {
    while pos < bytes.len() {
        let b = bytes[pos];
        if b.is_ascii_alphanumeric()
            || b == b'_'
            || (b == b'-' && bytes.get(pos + 1).is_some_and(u8::is_ascii_alphabetic))
        {
            pos += 1;
        } else {
            break;
        }
    }
    pos
}

fn vendor_end(text: &str, start: usize) -> Option<usize> {
    let rest = &text[start..];
    let prefix = ["-webkit-", "-apple-", "-exact-"]
        .iter()
        .find(|prefix| rest.starts_with(**prefix))?;
    let bytes = text.as_bytes();
    let name = start + prefix.len();
    if !bytes.get(name).is_some_and(u8::is_ascii_alphabetic) {
        return None;
    }
    let end = ident_end(bytes, name);
    let tail = text[end..].trim_start_matches([' ', '\t']);
    (tail.starts_with('=') && !tail.starts_with("==")).then_some(end)
}

fn string(text: &str, start: usize) -> Result<(u8, usize), u32> {
    let bytes = text.as_bytes();
    let mut pos = start + 1;
    while pos < bytes.len() {
        match bytes[pos] {
            b'"' => return Ok((3, pos + 1)),
            b'\\' => {
                pos += 1;
                if !matches!(
                    bytes.get(pos),
                    Some(b'n' | b't' | b'"' | b'\\' | b'`' | b'$')
                ) {
                    return Err(4);
                }
                pos += 1;
            }
            _ => pos += 1,
        }
    }
    Err(5)
}

// [observed] The ladder template_end uses explicit frames, avoiding recursion.
// [inferred] Zero encodes template text; positive values encode brace depth.
unsafe fn template_end(
    bytes: &[u8],
    start: usize,
    scratch: *mut Token,
    cap: usize,
) -> Option<usize> {
    let mut frames = Frames {
        ptr: scratch,
        len: 0,
        cap,
    };
    frames.push(0);
    let mut pos = start + 1;
    while pos < bytes.len() {
        let b = bytes[pos];
        if b == b'\\' {
            pos += 2;
            continue;
        }
        match frames.top()? {
            0 => match b {
                b'`' => {
                    frames.pop();
                    if frames.is_empty() {
                        return Some(pos + 1);
                    }
                }
                b'$' if bytes.get(pos + 1) == Some(&b'{') => {
                    frames.push(1);
                    pos += 1;
                }
                _ => {}
            },
            depth => match b {
                b'{' => frames.set_top(depth + 1),
                b'}' => {
                    frames.set_top(depth - 1);
                    if depth == 1 {
                        frames.pop();
                    }
                }
                b'`' => frames.push(0),
                b'"' => {
                    pos += 1;
                    while pos < bytes.len() && bytes[pos] != b'"' {
                        pos += if bytes[pos] == b'\\' { 2 } else { 1 };
                    }
                    if pos >= bytes.len() {
                        return None;
                    }
                }
                _ => {}
            },
        }
        pos += 1;
    }
    None
}

unsafe fn scan(
    text: &str,
    start: usize,
    scratch: *mut Token,
    cap: usize,
) -> Result<(u8, usize), u32> {
    let bytes = text.as_bytes();
    let b = bytes[start];
    if b.is_ascii_alphabetic() || b == b'_' {
        let end = ident_end(bytes, start);
        return Ok((1, end));
    }
    if b == b'-' {
        if let Some(end) = vendor_end(text, start) {
            return Ok((1, end));
        }
    }
    if b.is_ascii_digit() {
        let mut end = start + 1;
        while bytes.get(end).is_some_and(u8::is_ascii_digit) {
            end += 1;
        }
        if bytes.get(end) == Some(&b'.') && bytes.get(end + 1).is_some_and(u8::is_ascii_digit) {
            end += 1;
            while bytes.get(end).is_some_and(u8::is_ascii_digit) {
                end += 1;
            }
        }
        let mut exponent = false;
        if matches!(bytes.get(end), Some(b'e' | b'E')) {
            let mut exp_end = end + 1;
            if matches!(bytes.get(exp_end), Some(b'+' | b'-')) {
                exp_end += 1;
            }
            let digits = exp_end;
            while bytes.get(exp_end).is_some_and(u8::is_ascii_digit) {
                exp_end += 1;
            }
            if exp_end > digits {
                end = exp_end;
                exponent = true;
            }
        }
        if exponent && lexer_common::number_overflows(&bytes[start..end]) {
            return Err(3);
        }
        return Ok((2, end));
    }
    match b {
        b'"' => return string(text, start),
        b'`' => {
            return template_end(bytes, start, scratch, cap)
                .map(|end| (4, end))
                .ok_or(6)
        }
        b'#' => {
            let mut end = start + 1;
            while bytes.get(end).is_some_and(u8::is_ascii_hexdigit) {
                end += 1;
            }
            if matches!(end - start - 1, 3 | 4 | 6 | 8)
                && !bytes
                    .get(end)
                    .is_some_and(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
            {
                return Ok((5, end));
            }
            return Err(7);
        }
        _ => {}
    }
    let rest = &text[start..];
    for (i, p) in ["==", "!=", "<=", ">=", "&&", "||", "=>"]
        .iter()
        .enumerate()
    {
        if rest.starts_with(p) {
            return Ok((16 + i as u8, start + 2));
        }
    }
    if let Some(i) = b"(){}[],:?.=+-*/%<>!".iter().position(|&p| p == b) {
        return Ok((23 + i as u8, start + 1));
    }
    Err(7)
}

#[derive(Clone, Copy)]
struct Level {
    indent: usize,
    attributes_only: bool,
}

/// [inferred] Fresh ladder lexer, writing records without allocation.
///
/// # Safety
/// [inferred] The caller must satisfy showcase/lexer/CONTRACT.md, including disjoint
/// buffers, UTF-8, the length limit, padding, and token/refusal capacities.
// @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — spans and all refusals inside lex
pub unsafe fn lex(
    src: *const u8,
    n: usize,
    toks: *mut Token,
    tok_cap: usize,
    refs: *mut Refusal,
) -> LexOut {
    let src = std::str::from_utf8_unchecked(std::slice::from_raw_parts(src, n));
    let mut tokens = Output {
        ptr: toks,
        cap: tok_cap,
        len: 0,
        last: None,
        enabled: true,
    };
    let mut nref = 0;
    let mut levels = Levels::new();
    levels.push(Level {
        indent: 0,
        attributes_only: true,
    });
    let mut saved_levels = Levels::new();
    let mut depth = 0usize;
    let mut line_count = 0;
    let mut offset = 0;
    for (index, raw) in src.lines().enumerate() {
        let line_start = offset;
        offset += raw.len();
        // [observed] str::lines strips CR only before LF; raw.len excludes it.
        if src.as_bytes().get(offset) == Some(&b'\r')
            && src.as_bytes().get(offset + 1) == Some(&b'\n')
        {
            offset += 1;
        }
        if src.as_bytes().get(offset) == Some(&b'\n') {
            offset += 1;
        }
        let line = index as u32 + 1;
        line_count = line;
        let text = raw.trim_end();
        let bytes = text.as_bytes();
        let indent = bytes
            .iter()
            .take_while(|&&b| b == b' ' || b == b'\t')
            .count();
        if indent == bytes.len() || text[indent..].starts_with("//") {
            continue;
        }
        if depth > 0 && indent == 0 {
            let end = bytes
                .iter()
                .take_while(|b| b.is_ascii_alphanumeric())
                .count();
            if matches!(
                &text[..end],
                "component" | "font" | "shape" | "style" | "fn" | "test"
            ) {
                depth = 0;
                let (at_line, at_col) = tokens
                    .last
                    .map_or((line, 1), |t| (t.line, (t.col_kind >> 8) + t.end - t.start));
                let at = tokens.last.map_or(line_start, |t| t.end as usize);
                tokens.push(Token {
                    start: at as u32,
                    end: at as u32,
                    line: at_line,
                    col_kind: (at_col << 8) | 6,
                });
            }
        }
        saved_levels.clone_from(&levels);
        let saved_depth = depth;
        let mut refusal = None;
        if depth == 0 {
            if bytes[..indent].contains(&b'\t') {
                refusal = Some(Refusal {
                    id: 1,
                    line,
                    col: 1,
                });
            } else if indent > levels.last().unwrap().indent {
                levels.push(Level {
                    indent,
                    attributes_only: true,
                });
                tokens.push(token(7, line, line_start, 0, 0));
            } else if indent < levels.last().unwrap().indent {
                let mut popped = 0;
                let mut attributes_only = false;
                while indent < levels.last().unwrap().indent {
                    attributes_only = levels.pop().unwrap().attributes_only;
                    popped += 1;
                }
                // [observed] The ladder permits one attribute-only block to shift its indent.
                if popped == 1 && indent > levels.last().unwrap().indent && attributes_only {
                    levels.push(Level {
                        indent,
                        attributes_only: true,
                    });
                } else {
                    for _ in 0..popped {
                        tokens.push(token(8, line, line_start, 0, 0));
                    }
                    for level in &mut levels[..] {
                        level.attributes_only = false;
                    }
                    if indent != levels.last().unwrap().indent {
                        refusal = Some(Refusal {
                            id: 2,
                            line,
                            col: 1,
                        });
                    }
                }
            }
        }
        let mut first_kinds = [0u8; 2];
        let mut scanned = 0;
        let mut pos = indent;
        while refusal.is_none() && pos < bytes.len() {
            if matches!(bytes[pos], b' ' | b'\t') {
                pos += 1;
                continue;
            }
            if text[pos..].starts_with("//") {
                break;
            }
            match scan(text, pos, toks.add(tokens.len), tok_cap - tokens.len) {
                Ok((kind, end)) => {
                    match kind {
                        23 | 25 | 27 => depth += 1,
                        24 | 26 | 28 => depth = depth.saturating_sub(1),
                        _ => {}
                    }
                    if scanned < 2 {
                        first_kinds[scanned] = kind;
                    }
                    scanned += 1;
                    tokens.push(token(kind, line, line_start, pos, end));
                    pos = end;
                }
                Err(id) => {
                    refusal = Some(Refusal {
                        id,
                        line,
                        col: pos as u32 + 1,
                    })
                }
            }
        }
        if let Some(err) = refusal {
            levels.clone_from(&saved_levels);
            if scanned > 0 {
                depth = 0;
                // [inferred] Recovery tokens are unobservable after a refusal.
                tokens.last = Some(token(
                    6,
                    line,
                    line_start,
                    err.col as usize - 1,
                    err.col as usize - 1,
                ));
            } else {
                depth = saved_depth;
            }
            refs.add(nref).write(err);
            nref += 1;
            tokens.enabled = false;
            if nref == 20 {
                return LexOut {
                    ntok: 0,
                    nref,
                    consumed: offset,
                };
            }
            continue;
        }
        let attribute = first_kinds == [1, 33];
        if !attribute {
            for level in &mut levels[..] {
                level.attributes_only = false;
            }
        }
        if depth == 0 {
            tokens.push(token(6, line, line_start, text.len(), text.len()));
        }
    }
    if nref != 0 {
        return LexOut {
            ntok: 0,
            nref,
            consumed: n,
        };
    }
    for _ in 1..levels.len() {
        tokens.push(token(8, line_count + 1, n, 0, 0));
    }
    tokens.push(token(9, line_count + 1, n, 0, 0));
    LexOut {
        ntok: tokens.len,
        nref: 0,
        consumed: n,
    }
}
