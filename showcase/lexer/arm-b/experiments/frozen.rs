//! [observed] Scalar Rust transcription of arm-c/laser/{lexer,scan}.lsr.
//! [inferred] Raw pointers keep the caller-buffer ABI without adding Rust slice
//! bounds checks to the Laser algorithm's explicit scan limits. No proof claim.
// @ref LLP 0002.003#36-benchmark-discipline — same algorithm, different source/compiler
use super::{scan, LexOut, Refusal, Token};
use std::{mem::MaybeUninit, ptr};

#[derive(Clone, Copy)]
struct Level {
    indent: usize,
    attributes: bool,
}
#[derive(Default)]
struct State {
    ntok: usize,
    nref: usize,
    depth: usize,
    line: u32,
    base: usize,
    seen: usize,
    first: u32,
    second: u32,
}
#[inline]
unsafe fn emit(toks: *mut Token, kind: u32, begin: usize, end: usize, col: usize, s: &mut State) {
    if s.nref == 0 {
        toks.add(s.ntok).write(Token {
            start: begin as u32,
            end: end as u32,
            line: s.line,
            col_kind: (col as u32) << 8 | kind,
        });
        s.ntok += 1;
    }
}
#[inline]
fn letter(c: u8) -> bool {
    c.is_ascii_alphabetic()
}
#[inline]
fn word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}
#[inline]
fn space(c: u8) -> bool {
    matches!(c, b' ' | b'\t')
}
#[inline]
unsafe fn at(b: *const u8, n: usize, i: usize) -> u8 {
    if i < n {
        *b.add(i)
    } else {
        0
    }
}
#[inline]
unsafe fn ident_end(b: *const u8, n: usize, start: usize, limit: usize) -> usize {
    if cfg!(feature = "port-vector") {
        return scan::ident(b, ptr::null(), ptr::null(), start).min(limit);
    }
    let mut i = start;
    while i < limit && (word(*b.add(i)) || *b.add(i) == b'-' && letter(at(b, n, i + 1))) {
        i += 1;
    }
    i
}
#[inline]
unsafe fn trimmed_end(b: *const u8, begin: usize, finish: usize) -> usize {
    let mut end = finish;
    while end > begin {
        let c = *b.add(end - 1);
        if c == 32 || (9..=13).contains(&c) {
            end -= 1;
            continue;
        }
        if end >= begin + 2 && *b.add(end - 2) == 194 && matches!(c, 133 | 160) {
            end -= 2;
            continue;
        }
        if end >= begin + 3 {
            let a = *b.add(end - 3);
            let d = *b.add(end - 2);
            if a == 225 && d == 154 && c == 128
                || a == 226
                    && d == 128
                    && ((128..=138).contains(&c) || matches!(c, 168 | 169 | 175))
                || a == 226 && d == 129 && c == 159
                || a == 227 && d == 128 && c == 128
            {
                end -= 3;
                continue;
            }
        }
        break;
    }
    end
}
#[inline]
unsafe fn declaration(b: *const u8, start: usize, limit: usize) -> bool {
    let mut end = start;
    while end < limit && (*b.add(end)).is_ascii_alphanumeric() {
        end += 1;
    }
    matches!(
        std::slice::from_raw_parts(b.add(start), end - start),
        b"component" | b"font" | b"shape" | b"style" | b"fn" | b"test"
    )
}
#[inline]
unsafe fn vendor_end(b: *const u8, n: usize, start: usize, limit: usize) -> usize {
    let rest = std::slice::from_raw_parts(b.add(start), limit - start);
    let prefix = if rest.len() > 8 && rest.starts_with(b"-webkit-") {
        8
    } else if rest.len() > 7 && (rest.starts_with(b"-apple-") || rest.starts_with(b"-exact-")) {
        7
    } else {
        return start;
    };
    if !letter(at(b, n, start + prefix)) {
        return start;
    }
    let end = ident_end(b, n, start + prefix, limit);
    let mut j = end;
    while j < limit && space(*b.add(j)) {
        j += 1;
    }
    if j < limit && *b.add(j) == b'=' && at(b, n, j + 1) != b'=' {
        end
    } else {
        start
    }
}
#[inline]
fn punct(c: u8, next: u8) -> u32 {
    match (c, next) {
        (b'=', b'=') => return 16,
        (b'!', b'=') => return 17,
        (b'<', b'=') => return 18,
        (b'>', b'=') => return 19,
        (b'&', b'&') => return 20,
        (b'|', b'|') => return 21,
        (b'=', b'>') => return 22,
        _ => {}
    }
    match c {
        b'(' => 23,
        b')' => 24,
        b'{' => 25,
        b'}' => 26,
        b'[' => 27,
        b']' => 28,
        b',' => 29,
        b':' => 30,
        b'?' => 31,
        b'.' => 32,
        b'=' => 33,
        b'+' => 34,
        b'-' => 35,
        b'*' => 36,
        b'/' => 37,
        b'%' => 38,
        b'<' => 39,
        b'>' => 40,
        b'!' => 41,
        _ => 0,
    }
}
unsafe fn frame(toks: *mut Token, at: usize, depth: u32) {
    toks.add(at).write(Token {
        start: depth,
        end: 0,
        line: 0,
        col_kind: 0,
    });
}
unsafe fn template_end(
    b: *const u8,
    n: usize,
    start: usize,
    limit: usize,
    scratch: usize,
    toks: *mut Token,
) -> Option<usize> {
    let mut frames = 1;
    frame(toks, scratch, 0);
    let mut i = start + 1;
    while i < limit {
        let c = *b.add(i);
        if c == b'\\' {
            i += 2;
            continue;
        }
        let depth = (*toks.add(scratch + frames - 1)).start;
        if depth == 0 {
            if c == b'`' {
                frames -= 1;
                if frames == 0 {
                    return Some(i + 1);
                }
            } else if c == b'$' && at(b, n, i + 1) == b'{' {
                frame(toks, scratch + frames, 1);
                frames += 1;
                i += 1;
            }
        } else if c == b'{' {
            (*toks.add(scratch + frames - 1)).start = depth + 1;
        } else if c == b'}' {
            if depth == 1 {
                frames -= 1;
            } else {
                (*toks.add(scratch + frames - 1)).start = depth - 1;
            }
        } else if c == b'`' {
            frame(toks, scratch + frames, 0);
            frames += 1;
        } else if c == b'"' {
            i += 1;
            while i < limit && *b.add(i) != b'"' {
                i += if *b.add(i) == b'\\' { 2 } else { 1 };
            }
            if i >= limit {
                return None;
            }
        }
        i += 1;
    }
    None
}
#[inline]
unsafe fn note(kind: u32, s: &mut State) {
    if s.seen == 0 {
        s.first = kind;
    }
    if s.seen == 1 {
        s.second = kind;
    }
    s.seen += 1;
}
#[inline]
unsafe fn scan_line(
    b: *const u8,
    n: usize,
    end: usize,
    start: usize,
    s: &mut State,
    toks: *mut Token,
    bad_col: &mut u32,
) -> u32 {
    let mut i = start;
    while i < end {
        let c = *b.add(i);
        if space(c) {
            i += 1;
            continue;
        }
        if c == b'/' && at(b, n, i + 1) == b'/' {
            break;
        }
        let begin = i;
        *bad_col = (begin - s.base + 1) as u32;
        if cfg!(feature = "port-fused") && (letter(c) || c == b'_') {
            i = ident_end(b, n, i + 1, end);
            note(1, s);
            emit(toks, 1, begin, i, begin - s.base + 1, s);
            while i < end && space(*b.add(i)) {
                i += 1;
            }
            let kind = match *b.add(i) {
                b'=' if !matches!(*b.add(i + 1), b'=' | b'>') => 33,
                b':' => 30,
                b',' => 29,
                b'(' => 23,
                _ => 0,
            };
            if i < end && kind != 0 {
                if kind == 23 {
                    s.depth += 1;
                }
                note(kind, s);
                emit(toks, kind, i, i + 1, i - s.base + 1, s);
                i += 1;
            }
            continue;
        }
        let vendor = if c == b'-' {
            vendor_end(b, n, i, end)
        } else {
            i
        };
        let kind;
        if letter(c) || c == b'_' || vendor > i {
            i = if vendor > i {
                vendor
            } else {
                ident_end(b, n, i, end)
            };
            kind = 1;
        } else if c.is_ascii_digit() {
            while i < end && (*b.add(i)).is_ascii_digit() {
                i += 1;
            }
            if i + 1 < end && *b.add(i) == b'.' && (*b.add(i + 1)).is_ascii_digit() {
                i += 1;
                while i < end && (*b.add(i)).is_ascii_digit() {
                    i += 1;
                }
            }
            let mut exponent = false;
            if i < end && matches!(*b.add(i), b'e' | b'E') {
                let mut j = i + 1;
                if j < end && matches!(*b.add(j), b'+' | b'-') {
                    j += 1;
                }
                if j < end && (*b.add(j)).is_ascii_digit() {
                    exponent = true;
                    i = j + 1;
                    while i < end && (*b.add(i)).is_ascii_digit() {
                        i += 1;
                    }
                }
            }
            if exponent
                && lexer_common::number_overflows(std::slice::from_raw_parts(
                    b.add(begin),
                    i - begin,
                ))
            {
                return 3;
            }
            kind = 2;
        } else if c == b'"' {
            i += 1;
            if cfg!(feature = "port-vector") {
                match scan::quoted(b, ptr::null(), i, end) {
                    Ok(q) => i = q,
                    Err(id) => return id,
                }
            } else {
                let mut closed = false;
                while i < end {
                    let ch = *b.add(i);
                    i += 1;
                    if ch == b'"' {
                        closed = true;
                        break;
                    }
                    if ch == b'\\' {
                        if i == end {
                            return 4;
                        }
                        let escaped = *b.add(i);
                        i += 1;
                        if !matches!(escaped, b'n' | b't' | b'"' | b'\\' | b'`' | b'$') {
                            return 4;
                        }
                    }
                }
                if !closed {
                    return 5;
                }
            }
            kind = 3;
        } else if c == b'`' {
            match template_end(b, n, i, end, s.ntok, toks) {
                Some(q) => i = q,
                None => return 6,
            }
            kind = 4;
        } else if c == b'#' {
            i += 1;
            while i < end && (*b.add(i)).is_ascii_hexdigit() {
                i += 1;
            }
            let count = i - begin - 1;
            if !(matches!(count, 3 | 4 | 6 | 8) && !word(at(b, n, i)) && at(b, n, i) != b'-') {
                return 7;
            }
            kind = 5;
        } else {
            kind = punct(c, if i + 1 < end { *b.add(i + 1) } else { 0 });
            if kind == 0 {
                return 7;
            }
            i += if kind <= 22 { 2 } else { 1 };
            if matches!(c, b'(' | b'[' | b'{') {
                s.depth += 1;
            }
            if matches!(c, b')' | b']' | b'}') && s.depth > 0 {
                s.depth -= 1;
            }
        }
        note(kind, s);
        emit(toks, kind, begin, i, begin - s.base + 1, s);
    }
    0
}

/// [inferred] Same safety preconditions as the ordinary arm-b lex entry.
pub unsafe fn lex(
    b: *const u8,
    n: usize,
    toks: *mut Token,
    _tok_cap: usize,
    refs: *mut Refusal,
) -> LexOut {
    let mut storage = [MaybeUninit::<Level>::uninit(); 5794];
    let mut backup = [MaybeUninit::<Level>::uninit(); 5794];
    let levels = storage.as_mut_ptr().cast::<Level>();
    let saved = backup.as_mut_ptr().cast::<Level>();
    let mut s = State::default();
    let mut count = 1;
    levels.write(Level {
        indent: 0,
        attributes: true,
    });
    let mut consumed = n;
    while s.base < n {
        s.line += 1;
        let mut physical_end = s.base;
        if cfg!(feature = "port-vector") {
            physical_end = scan::newline(b, ptr::null(), ptr::null(), physical_end).min(n);
        } else {
            while physical_end < n && *b.add(physical_end) != b'\n' {
                physical_end += 1;
            }
        }
        let next = if physical_end < n {
            physical_end + 1
        } else {
            n
        };
        let end = trimmed_end(b, s.base, physical_end);
        let mut pos = s.base;
        let mut tab = false;
        while pos < end && space(*b.add(pos)) {
            if *b.add(pos) == b'\t' {
                tab = true;
            }
            pos += 1;
        }
        if pos == end || *b.add(pos) == b'/' && at(b, n, pos + 1) == b'/' {
            s.base = next;
            continue;
        }
        let indent = pos - s.base;
        if s.depth > 0 && indent == 0 && declaration(b, pos, end) {
            s.depth = 0;
            if s.nref == 0 && s.ntok > 0 {
                let last = *toks.add(s.ntok - 1);
                toks.add(s.ntok).write(Token {
                    start: last.end,
                    end: last.end,
                    line: last.line,
                    col_kind: ((last.col_kind >> 8) + last.end - last.start) << 8 | 6,
                });
                s.ntok += 1;
            } else {
                emit(toks, 6, s.base, s.base, 1, &mut s);
            }
        }
        let saved_count = count;
        let saved_depth = s.depth;
        for j in 0..count {
            saved.add(j).write(*levels.add(j));
        }
        let mut refusal = 0;
        let mut bad_col = 1;
        if s.depth == 0 {
            if tab {
                refusal = 1;
            } else if indent > (*levels.add(count - 1)).indent {
                levels.add(count).write(Level {
                    indent,
                    attributes: true,
                });
                count += 1;
                emit(toks, 7, s.base, s.base, 1, &mut s);
            } else if indent < (*levels.add(count - 1)).indent {
                let mut popped = 0;
                let mut only_attributes = false;
                while indent < (*levels.add(count - 1)).indent {
                    only_attributes = (*levels.add(count - 1)).attributes;
                    count -= 1;
                    popped += 1;
                }
                if popped == 1 && indent > (*levels.add(count - 1)).indent && only_attributes {
                    levels.add(count).write(Level {
                        indent,
                        attributes: true,
                    });
                    count += 1;
                } else {
                    for _ in 0..popped {
                        emit(toks, 8, s.base, s.base, 1, &mut s);
                    }
                    for j in 0..count {
                        (*levels.add(j)).attributes = false;
                    }
                    if indent != (*levels.add(count - 1)).indent {
                        refusal = 2;
                    }
                }
            }
        }
        s.seen = 0;
        s.first = 0;
        s.second = 0;
        if refusal == 0 {
            refusal = scan_line(b, n, end, pos, &mut s, toks, &mut bad_col);
        }
        if refusal != 0 {
            count = saved_count;
            for j in 0..count {
                levels.add(j).write(*saved.add(j));
            }
            s.depth = if s.seen > 0 { 0 } else { saved_depth };
            refs.add(s.nref).write(Refusal {
                id: refusal,
                line: s.line,
                col: bad_col,
            });
            s.nref += 1;
            if s.nref == 20 {
                consumed = next;
                break;
            }
        } else {
            if s.first != 1 || s.second != 33 {
                for j in 0..count {
                    (*levels.add(j)).attributes = false;
                }
            }
            if s.depth == 0 {
                emit(toks, 6, end, end, end - s.base + 1, &mut s);
            }
        }
        s.base = next;
    }
    if s.nref == 0 {
        s.line += 1;
        for _ in 1..count {
            emit(toks, 8, n, n, 1, &mut s);
        }
        emit(toks, 9, n, n, 1, &mut s);
    }
    LexOut {
        ntok: if s.nref == 0 { s.ntok } else { 0 },
        nref: s.nref,
        consumed,
    }
}
