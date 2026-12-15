//! Span, token kinds, and lossless trivia-preserving lexer for Laser v2 Beam syntax.
//!
//! @ref LLP 0011.000#21-lexical-structure — Beam lexical rules and keywords

/// Byte-offset source span `[start, end)`.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

impl Span {
    #[inline]
    pub const fn new(start: u32, end: u32) -> Self {
        Self { start, end }
    }

    #[inline]
    pub const fn merge(self, other: Self) -> Self {
        let start = if self.start < other.start {
            self.start
        } else {
            other.start
        };
        let end = if self.end > other.end {
            self.end
        } else {
            other.end
        };
        Self { start, end }
    }
}

/// All lexical token kinds, including lossless trivia (`Whitespace`, `Newline`, `Comment`).
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum TokenKind {
    // Trivia (preserved in lossless CST)
    Whitespace,
    Newline,
    Comment,

    // Keywords (30 locked core keywords)
    KwUse,
    KwPub,
    KwRecord,
    KwSlab,
    KwReprC,
    KwSum,
    KwType,
    KwExtern,
    KwFn,
    KwLet,
    KwVar,
    KwIn,
    KwOut,
    KwInOut,
    KwMove,
    KwProject,
    KwWith,
    KwGive,
    KwFor,
    KwWhile,
    KwIf,
    KwElse,
    KwMatch,
    KwReturn,
    KwFail,
    KwTry,
    KwTailcall,
    KwBreak,
    KwContinue,
    KwComptime,
    KwConst,

    // Boolean literals
    KwTrue,
    KwFalse,

    // Identifiers and literals
    Ident,
    IntLit,
    FloatLit,
    InvalidNumber,
    ByteLit,
    ByteStrLit,
    StrLit,

    // Delimiters
    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,

    // Punctuation
    Comma,
    Colon,
    Dot,
    DotDot,
    At,
    Arrow,    // ->
    FatArrow, // =>
    Eq,       // =
    PlusEq,   // +=
    MinusEq,  // -=
    PlusPctEq, // +%=
    MinusPctEq, // -%=

    // Operators
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    PlusPct,  // +%
    MinusPct, // -%
    StarPct,  // *%
    Bang,
    EqEq,
    BangEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    AmpAmp,
    PipePipe,
    Amp,
    Pipe,
    Caret,
    Tilde,
    Shl,
    Shr,

    // Special / error
    Error,
    Eof,
}

impl TokenKind {
    #[inline]
    pub const fn is_trivia(self) -> bool {
        matches!(self, Self::Whitespace | Self::Newline | Self::Comment)
    }

    #[inline]
    pub const fn is_mode(self) -> bool {
        matches!(
            self,
            Self::KwIn | Self::KwOut | Self::KwInOut | Self::KwMove
        )
    }
}

/// One raw token indexing directly into the original source string (zero allocation).
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

impl Token {
    #[inline]
    pub fn text<'a>(&self, src: &'a str) -> &'a str {
        &src[self.span.start as usize..self.span.end as usize]
    }
}

/// Tokenize `src` into a lossless stream whose concatenated slices equal `src` byte-for-byte
/// (followed by a single `Eof` token at `src.len()`).
pub fn lex(src: &str) -> Vec<Token> {
    let bytes = src.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut out = Vec::with_capacity(len / 4 + 8);

    while i < len {
        let start = i;
        let b = bytes[i];
        match b {
            b' ' | b'\t' | b'\r' => {
                i += 1;
                while i < len && matches!(bytes[i], b' ' | b'\t' | b'\r') {
                    i += 1;
                }
                out.push(Token {
                    kind: TokenKind::Whitespace,
                    span: Span::new(start as u32, i as u32),
                });
            }
            b'\n' => {
                i += 1;
                out.push(Token {
                    kind: TokenKind::Newline,
                    span: Span::new(start as u32, i as u32),
                });
            }
            b'/' if i + 1 < len && bytes[i + 1] == b'/' => {
                i += 2;
                while i < len && bytes[i] != b'\n' {
                    i += 1;
                }
                out.push(Token {
                    kind: TokenKind::Comment,
                    span: Span::new(start as u32, i as u32),
                });
            }
            b'b' if i + 1 < len && bytes[i + 1] == b'\'' => {
                i += 2;
                let mut closed = false;
                while i < len {
                    if bytes[i] == b'\\' && i + 1 < len {
                        i += 2;
                        continue;
                    }
                    if bytes[i] == b'\'' {
                        i += 1;
                        closed = true;
                        break;
                    }
                    if bytes[i] == b'\n' {
                        break;
                    }
                    i += 1;
                }
                out.push(Token {
                    kind: if closed {
                        TokenKind::ByteLit
                    } else {
                        TokenKind::Error
                    },
                    span: Span::new(start as u32, i as u32),
                });
            }
            b'b' if i + 1 < len && bytes[i + 1] == b'"' => {
                i += 2;
                let closed = scan_quoted(bytes, &mut i, b'"');
                out.push(Token {
                    kind: if closed {
                        TokenKind::ByteStrLit
                    } else {
                        TokenKind::Error
                    },
                    span: Span::new(start as u32, i as u32),
                });
            }
            b'"' => {
                i += 1;
                let closed = scan_quoted(bytes, &mut i, b'"');
                out.push(Token {
                    kind: if closed {
                        TokenKind::StrLit
                    } else {
                        TokenKind::Error
                    },
                    span: Span::new(start as u32, i as u32),
                });
            }
            b'0'..=b'9' => {
                let mut kind = scan_number(bytes, &mut i);
                // @ref LLP 0043.010#decision-for-this-trial — do not turn
                // 1e-9 into an integer followed by the statement e-9.
                if bytes.get(i).is_some_and(u8::is_ascii_alphabetic) {
                    kind = TokenKind::InvalidNumber;
                    if matches!(bytes[i], b'e' | b'E')
                        && matches!(bytes.get(i + 1), Some(b'+' | b'-'))
                    {
                        i += 2;
                    }
                    while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                        i += 1;
                    }
                }
                out.push(Token {
                    kind,
                    span: Span::new(start as u32, i as u32),
                });
            }
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                i += 1;
                while i < len
                    && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_')
                {
                    i += 1;
                }
                let kind = keyword_or_ident(&src[start..i]);
                out.push(Token {
                    kind,
                    span: Span::new(start as u32, i as u32),
                });
            }
            _ => {
                let kind = scan_punct(bytes, &mut i);
                out.push(Token {
                    kind,
                    span: Span::new(start as u32, i as u32),
                });
            }
        }
    }

    out.push(Token {
        kind: TokenKind::Eof,
        span: Span::new(len as u32, len as u32),
    });
    out
}

fn scan_quoted(bytes: &[u8], i: &mut usize, quote: u8) -> bool {
    let len = bytes.len();
    while *i < len {
        let c = bytes[*i];
        if c == b'\\' && *i + 1 < len {
            *i += 2;
            continue;
        }
        if c == quote {
            *i += 1;
            return true;
        }
        if c == b'\n' {
            return false;
        }
        *i += 1;
    }
    false
}

pub(crate) const NUMBER_SUFFIX: &str = "a number cannot touch a name. Write a decimal point before an exponent (for example 1.0e-9), or separate the statements";

fn scan_number(bytes: &[u8], i: &mut usize) -> TokenKind {
    let len = bytes.len();
    if bytes[*i] == b'0' && *i + 1 < len && matches!(bytes[*i + 1], b'x' | b'X') {
        *i += 2;
        while *i < len && (bytes[*i].is_ascii_hexdigit() || bytes[*i] == b'_') {
            *i += 1;
        }
        return TokenKind::IntLit;
    }
    if bytes[*i] == b'0' && *i + 1 < len && matches!(bytes[*i + 1], b'b' | b'B') {
        *i += 2;
        while *i < len && matches!(bytes[*i], b'0' | b'1' | b'_') {
            *i += 1;
        }
        return TokenKind::IntLit;
    }
    while *i < len && (bytes[*i].is_ascii_digit() || bytes[*i] == b'_') {
        *i += 1;
    }
    // Float only if `.` is followed by an ASCII digit (never `0..n` range!)
    if *i + 1 < len && bytes[*i] == b'.' && bytes[*i + 1].is_ascii_digit() {
        *i += 1;
        while *i < len && (bytes[*i].is_ascii_digit() || bytes[*i] == b'_') {
            *i += 1;
        }
        if *i < len && matches!(bytes[*i], b'e' | b'E') {
            let save = *i;
            *i += 1;
            if *i < len && matches!(bytes[*i], b'+' | b'-') {
                *i += 1;
            }
            if *i < len && bytes[*i].is_ascii_digit() {
                while *i < len && (bytes[*i].is_ascii_digit() || bytes[*i] == b'_') {
                    *i += 1;
                }
            } else {
                *i = save;
            }
        }
        return TokenKind::FloatLit;
    }
    TokenKind::IntLit
}

fn scan_punct(bytes: &[u8], i: &mut usize) -> TokenKind {
    let b = bytes[*i];
    let b1 = bytes.get(*i + 1).copied();
    let b2 = bytes.get(*i + 2).copied();
    match (b, b1, b2) {
        (b'+', Some(b'%'), Some(b'=')) => {
            *i += 3;
            TokenKind::PlusPctEq
        }
        (b'-', Some(b'%'), Some(b'=')) => {
            *i += 3;
            TokenKind::MinusPctEq
        }
        (b'-', Some(b'>'), _) => {
            *i += 2;
            TokenKind::Arrow
        }
        (b'=', Some(b'>'), _) => {
            *i += 2;
            TokenKind::FatArrow
        }
        (b'=', Some(b'='), _) => {
            *i += 2;
            TokenKind::EqEq
        }
        (b'!', Some(b'='), _) => {
            *i += 2;
            TokenKind::BangEq
        }
        (b'<', Some(b'='), _) => {
            *i += 2;
            TokenKind::LtEq
        }
        (b'>', Some(b'='), _) => {
            *i += 2;
            TokenKind::GtEq
        }
        (b'<', Some(b'<'), _) => {
            *i += 2;
            TokenKind::Shl
        }
        (b'>', Some(b'>'), _) => {
            *i += 2;
            TokenKind::Shr
        }
        (b'&', Some(b'&'), _) => {
            *i += 2;
            TokenKind::AmpAmp
        }
        (b'|', Some(b'|'), _) => {
            *i += 2;
            TokenKind::PipePipe
        }
        (b'.', Some(b'.'), _) => {
            *i += 2;
            TokenKind::DotDot
        }
        (b'+', Some(b'='), _) => {
            *i += 2;
            TokenKind::PlusEq
        }
        (b'-', Some(b'='), _) => {
            *i += 2;
            TokenKind::MinusEq
        }
        (b'+', Some(b'%'), _) => {
            *i += 2;
            TokenKind::PlusPct
        }
        (b'-', Some(b'%'), _) => {
            *i += 2;
            TokenKind::MinusPct
        }
        (b'*', Some(b'%'), _) => {
            *i += 2;
            TokenKind::StarPct
        }
        (b'(', _, _) => {
            *i += 1;
            TokenKind::LParen
        }
        (b')', _, _) => {
            *i += 1;
            TokenKind::RParen
        }
        (b'[', _, _) => {
            *i += 1;
            TokenKind::LBracket
        }
        (b']', _, _) => {
            *i += 1;
            TokenKind::RBracket
        }
        (b'{', _, _) => {
            *i += 1;
            TokenKind::LBrace
        }
        (b'}', _, _) => {
            *i += 1;
            TokenKind::RBrace
        }
        (b',', _, _) => {
            *i += 1;
            TokenKind::Comma
        }
        (b':', _, _) => {
            *i += 1;
            TokenKind::Colon
        }
        (b'.', _, _) => {
            *i += 1;
            TokenKind::Dot
        }
        (b'@', _, _) => {
            *i += 1;
            TokenKind::At
        }
        (b'=', _, _) => {
            *i += 1;
            TokenKind::Eq
        }
        (b'+', _, _) => {
            *i += 1;
            TokenKind::Plus
        }
        (b'-', _, _) => {
            *i += 1;
            TokenKind::Minus
        }
        (b'*', _, _) => {
            *i += 1;
            TokenKind::Star
        }
        (b'/', _, _) => {
            *i += 1;
            TokenKind::Slash
        }
        (b'%', _, _) => {
            *i += 1;
            TokenKind::Percent
        }
        (b'!', _, _) => {
            *i += 1;
            TokenKind::Bang
        }
        (b'<', _, _) => {
            *i += 1;
            TokenKind::Lt
        }
        (b'>', _, _) => {
            *i += 1;
            TokenKind::Gt
        }
        (b'&', _, _) => {
            *i += 1;
            TokenKind::Amp
        }
        (b'|', _, _) => {
            *i += 1;
            TokenKind::Pipe
        }
        (b'^', _, _) => {
            *i += 1;
            TokenKind::Caret
        }
        (b'~', _, _) => {
            *i += 1;
            TokenKind::Tilde
        }
        _ => {
            // Advance by one UTF-8 scalar so spans always stay on char boundaries.
            let mut step = 1usize;
            while *i + step < bytes.len() && (bytes[*i + step] & 0xC0) == 0x80 {
                step += 1;
            }
            *i += step;
            TokenKind::Error
        }
    }
}

fn keyword_or_ident(s: &str) -> TokenKind {
    match s {
        "use" => TokenKind::KwUse,
        "pub" => TokenKind::KwPub,
        "record" => TokenKind::KwRecord,
        "slab" => TokenKind::KwSlab,
        "repr_c" => TokenKind::KwReprC,
        "sum" => TokenKind::KwSum,
        "type" => TokenKind::KwType,
        "extern" => TokenKind::KwExtern,
        "fn" => TokenKind::KwFn,
        "let" => TokenKind::KwLet,
        "var" => TokenKind::KwVar,
        "in" => TokenKind::KwIn,
        "out" => TokenKind::KwOut,
        "inout" => TokenKind::KwInOut,
        "move" => TokenKind::KwMove,
        "project" => TokenKind::KwProject,
        "with" => TokenKind::KwWith,
        "give" => TokenKind::KwGive,
        "for" => TokenKind::KwFor,
        "while" => TokenKind::KwWhile,
        "if" => TokenKind::KwIf,
        "else" => TokenKind::KwElse,
        "match" => TokenKind::KwMatch,
        "return" => TokenKind::KwReturn,
        "fail" => TokenKind::KwFail,
        "try" => TokenKind::KwTry,
        "tailcall" => TokenKind::KwTailcall,
        "break" => TokenKind::KwBreak,
        "continue" => TokenKind::KwContinue,
        "comptime" => TokenKind::KwComptime,
        "const" => TokenKind::KwConst,
        "true" => TokenKind::KwTrue,
        "false" => TokenKind::KwFalse,
        _ => TokenKind::Ident,
    }
}
