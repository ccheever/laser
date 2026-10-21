//! Tokens produced by the lexer.
//!
//! Newlines are tokens: statements end at a newline unless the line is
//! syntactically incomplete (an open bracket, a trailing operator, or a
//! trailing `.`). The parser decides which newlines terminate.
//! @ref LLP 0001.002#2-lexical-structure — newline termination, no `;`

use laser_core::Span;

#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TokenKind {
    Ident(String),
    /// A keyword from [`crate::ast::KEYWORDS`].
    Keyword(&'static str),
    Int(u128),
    /// Text as written, so the printer round-trips it.
    Float(String),
    Str(String),
    Bytes(Vec<u8>),
    /// Raw template: literal pieces and the spans of `${…}` holes, which the
    /// parser lexes and parses recursively.
    Template(Vec<TemplateRaw>),
    /// A `///` line, without the marker and one leading space.
    DocComment(String),
    /// One or more newlines (and ordinary comments) collapsed.
    Newline,
    Punct(Punct),
    Eof,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TemplateRaw {
    Str(String),
    /// Byte span of the expression source inside `${` `}`.
    Hole(Span),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Punct {
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Comma,
    /// Retained only for error recovery; Laser never accepts semicolons.
    Semicolon,
    Dot,
    DotDot,
    DotDotEq,
    Colon,
    ColonColon,
    Apostrophe,
    Arrow,
    FatArrow,
    Bang,
    Question,
    At,
    Hash,
    Pipe,
    PipePipe,
    Amp,
    AmpAmp,
    Caret,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Eq,
    EqEq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Shl,
    Shr,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    PercentEq,
}

impl Punct {
    pub fn as_str(self) -> &'static str {
        match self {
            Punct::LParen => "(",
            Punct::RParen => ")",
            Punct::LBrace => "{",
            Punct::RBrace => "}",
            Punct::LBracket => "[",
            Punct::RBracket => "]",
            Punct::Comma => ",",
            Punct::Semicolon => ";",
            Punct::Dot => ".",
            Punct::DotDot => "..",
            Punct::DotDotEq => "..=",
            Punct::Colon => ":",
            Punct::ColonColon => "::",
            Punct::Apostrophe => "'",
            Punct::Arrow => "->",
            Punct::FatArrow => "=>",
            Punct::Bang => "!",
            Punct::Question => "?",
            Punct::At => "@",
            Punct::Hash => "#",
            Punct::Pipe => "|",
            Punct::PipePipe => "||",
            Punct::Amp => "&",
            Punct::AmpAmp => "&&",
            Punct::Caret => "^",
            Punct::Plus => "+",
            Punct::Minus => "-",
            Punct::Star => "*",
            Punct::Slash => "/",
            Punct::Percent => "%",
            Punct::Eq => "=",
            Punct::EqEq => "==",
            Punct::Ne => "!=",
            Punct::Lt => "<",
            Punct::Le => "<=",
            Punct::Gt => ">",
            Punct::Ge => ">=",
            Punct::Shl => "<<",
            Punct::Shr => ">>",
            Punct::PlusEq => "+=",
            Punct::MinusEq => "-=",
            Punct::StarEq => "*=",
            Punct::SlashEq => "/=",
            Punct::PercentEq => "%=",
        }
    }
}
