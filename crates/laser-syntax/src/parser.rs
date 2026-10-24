//! Recovering recursive-descent parser, with Pratt expression precedence.

use crate::ast::*;
use crate::lexer::lex_range;
use crate::token::{Punct, Token, TokenKind};
use laser_core::diag::Diagnostics;
use laser_core::{Diagnostic, FileId, NodeId, Span};

#[cfg(test)]
mod composition_tests;
mod divergences;
mod expr;
mod items;
pub(crate) mod nodes;
mod patterns;
mod shapes;
mod types;

// @ref LLP 0001.002#2-lexical-structure — braces delimit statement scopes.
// Only incomplete lines continue. Parentheses and brackets suppress newlines,
// but a nested brace starts a block with its own newline-terminated statements.
// `>`/`>>` may close generics: their continuation is decided when the expression
// parser consumes an operator, so a generic-typed field can still end its line.
fn continuations(tokens: Vec<Token>) -> Vec<Token> {
    use Punct::*;
    let mut out: Vec<Token> = Vec::new();
    let mut groups = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        if token.kind == TokenKind::Newline {
            let previous = out.last().map(|t| &t.kind);
            let next = tokens[i + 1..]
                .iter()
                .find(|t| t.kind != TokenKind::Newline)
                .map(|t| &t.kind);
            let incomplete = matches!(
                previous,
                Some(TokenKind::Punct(
                    LParen
                        | LBracket
                        | Comma
                        | Plus
                        | Minus
                        | Star
                        | Slash
                        | Percent
                        | EqEq
                        | Ne
                        | Lt
                        | Le
                        | Shl
                        | Amp
                        | AmpAmp
                        | Pipe
                        | PipePipe
                        | Caret
                        | Dot
                        | Eq
                        | Arrow
                        | FatArrow
                        | Colon
                        | Bang
                        | PlusEq
                        | MinusEq
                        | StarEq
                        | SlashEq
                        | PercentEq
                        | DotDot
                        | DotDotEq
                )) | Some(TokenKind::Keyword("as" | "await"))
            );
            let continues = matches!(
                next,
                Some(TokenKind::Punct(Dot | RParen | RBracket)) | Some(TokenKind::Keyword("else"))
            );
            if matches!(groups.last(), Some(LParen | LBracket)) || incomplete || continues {
                continue;
            }
        }
        if let TokenKind::Punct(p) = token.kind {
            match p {
                LParen | LBracket | LBrace => groups.push(p),
                RParen | RBracket | RBrace => {
                    groups.pop();
                }
                _ => {}
            }
        }
        out.push(token.clone());
    }
    out
}

/// Node ids are assigned after recovery, in structural preorder, including
/// expressions inside template holes. Failed speculative parses consume none.
pub fn parse_file(
    file: FileId,
    text: &str,
    first_node_id: u32,
    diags: &mut Diagnostics,
) -> (File, u32) {
    let tokens = continuations(crate::lex(file, text, diags));
    let mut parser = Parser {
        file,
        text,
        tokens,
        pos: 0,
        last_span: Span::new(file, 0, 0),
        expr_stops: Vec::new(),
        type_args_in_expr: false,
        uses_boundary: UsesBoundary::Declaration,
        diags,
    };
    let mut ast = File {
        id: NodeId::DUMMY,
        span: Span::new(file, 0, text.len() as u32),
        file,
        profile: None,
        items: vec![],
    };
    parser.newlines();
    let mut saw_item = false;
    while !parser.eof() {
        let start = parser.pos;
        match parser.item(true, !saw_item, &mut ast.profile) {
            Ok(Some(item)) => {
                ast.items.push(item);
                saw_item = true;
            }
            Ok(None) => {}
            Err(()) => {
                saw_item = true;
                parser.recover(start);
            }
        }
        parser.newlines();
    }
    let mut next = first_node_id;
    nodes::file(&mut ast, &mut |id| {
        *id = NodeId(next);
        next += 1;
    });
    (ast, next)
}

type Parsed<T> = Result<T, ()>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum UsesBoundary {
    Declaration,
    Group,
    List,
}

struct Parser<'a> {
    file: FileId,
    text: &'a str,
    tokens: Vec<Token>,
    pos: usize,
    last_span: Span,
    expr_stops: Vec<Punct>,
    type_args_in_expr: bool,
    uses_boundary: UsesBoundary,
    diags: &'a mut Diagnostics,
}

impl Parser<'_> {
    fn current(&self) -> &Token {
        &self.tokens[self.pos]
    }
    fn kind(&self) -> &TokenKind {
        &self.current().kind
    }
    fn span(&self) -> Span {
        self.current().span
    }
    fn end_span(&self, start: Span) -> Span {
        start.to(self.last_span)
    }
    fn bump(&mut self) -> Token {
        let token = self.current().clone();
        self.last_span = token.span;
        if !self.eof() {
            self.pos += 1;
        }
        token
    }
    fn eof(&self) -> bool {
        matches!(self.kind(), TokenKind::Eof)
    }
    fn at(&self, p: Punct) -> bool {
        *self.kind() == TokenKind::Punct(p)
    }
    fn kw(&self, k: &str) -> bool {
        matches!(self.kind(), TokenKind::Keyword(s) if *s == k)
    }
    fn contextual(&self, word: &str) -> bool {
        matches!(self.kind(), TokenKind::Ident(s) if s == word)
    }
    fn eat_contextual(&mut self, word: &str) -> bool {
        if self.contextual(word) {
            self.bump();
            true
        } else {
            false
        }
    }
    fn eat(&mut self, p: Punct) -> bool {
        if self.at(p) {
            self.bump();
            true
        } else {
            false
        }
    }
    fn eat_kw(&mut self, k: &str) -> bool {
        if self.kw(k) {
            self.bump();
            true
        } else {
            false
        }
    }
    fn expect(&mut self, p: Punct) -> Parsed<()> {
        if self.eat(p) {
            Ok(())
        } else {
            self.expected(&format!("`{}`", p.as_str()))
        }
    }
    fn expect_kw(&mut self, k: &str) -> Parsed<()> {
        if self.eat_kw(k) {
            Ok(())
        } else {
            self.expected(&format!("`{k}`"))
        }
    }
    fn expected<T>(&mut self, expected: &str) -> Parsed<T> {
        let code = if self.eof() {
            "E_UNEXPECTED_EOF"
        } else {
            "E_UNEXPECTED_TOKEN"
        };
        self.diags.push(
            Diagnostic::error(
                code,
                self.span(),
                format!("expected {expected}, found {:?}", self.kind()),
            )
            .needs_intent("needs the author's intent"),
        );
        Err(())
    }
    fn newlines(&mut self) {
        while matches!(
            self.kind(),
            TokenKind::Newline | TokenKind::Punct(Punct::Semicolon)
        ) {
            self.bump();
        }
    }
    fn separator(&mut self, close: Punct) -> Parsed<()> {
        if self.eat(Punct::Comma) {
            self.newlines();
            Ok(())
        } else if matches!(self.kind(), TokenKind::Newline) {
            self.newlines();
            Ok(())
        } else if self.at(close) {
            Ok(())
        } else {
            self.expected(&format!("`,` or newline or `{}`", close.as_str()))
        }
    }
    fn ident(&mut self) -> Parsed<Ident> {
        match self.kind() {
            TokenKind::Ident(s) => {
                let name = s.clone();
                let span = self.bump().span;
                Ok(Ident {
                    id: NodeId::DUMMY,
                    span,
                    name,
                })
            }
            TokenKind::Keyword("self" | "Self" | "value") => {
                let token = self.bump();
                let TokenKind::Keyword(name) = token.kind else {
                    unreachable!()
                };
                Ok(Ident {
                    id: NodeId::DUMMY,
                    span: token.span,
                    name: name.into(),
                })
            }
            _ => self.expected("identifier"),
        }
    }
    fn word(&mut self) -> Parsed<Ident> {
        if let TokenKind::Keyword(s) = self.kind() {
            let name = (*s).into();
            let span = self.bump().span;
            Ok(Ident {
                id: NodeId::DUMMY,
                span,
                name,
            })
        } else {
            self.ident()
        }
    }
    // Rust-only recovery must not change Laser expression/type lookahead.
    fn recovery_item(&self, index: usize) -> bool {
        matches!(&self.tokens[index].kind, TokenKind::Ident(s) if s == "struct" || s == "use")
            && matches!(
                self.tokens.get(index + 1).map(|t| &t.kind),
                Some(TokenKind::Ident(_))
            )
    }
    fn starts_item(&self, index: usize) -> bool {
        let next = self.tokens.get(index + 1).map(|t| &t.kind);
        if matches!(&self.tokens[index].kind, TokenKind::Ident(s) if s == "property") {
            return matches!(next, Some(TokenKind::Str(_)));
        }
        match self.tokens[index].kind {
            TokenKind::Keyword("value" | "object" | "frozen") => {
                return matches!(next, Some(TokenKind::Keyword("type")));
            }
            TokenKind::Keyword("async") => {
                return matches!(next, Some(TokenKind::Keyword("fn")));
            }
            TokenKind::Punct(Punct::Hash) => {
                return matches!(next, Some(TokenKind::Punct(Punct::LBracket)));
            }
            _ => {}
        }
        matches!(
            self.tokens[index].kind,
            TokenKind::Keyword(
                "fn" | "pub"
                    | "type"
                    | "enum"
                    | "trait"
                    | "impl"
                    | "resource"
                    | "const"
                    | "import"
                    | "test"
            ) | TokenKind::DocComment(_)
        )
    }
    fn recover(&mut self, start: usize) {
        // Balanced containers win over indentation, including members at column one.
        // Only genuinely unmatched openers need the missing-brace fallback.
        let mut unmatched = Vec::new();
        for next in start..self.tokens.len() {
            match self.tokens[next].kind {
                TokenKind::Punct(Punct::LBrace) => unmatched.push(next),
                TokenKind::Punct(Punct::RBrace) => {
                    unmatched.pop();
                }
                _ => {}
            }
        }
        let mut braces = Vec::new();
        let mut next = start;
        while next < self.tokens.len() - 1 {
            let token = &self.tokens[next];
            let offset = token.span.start as usize;
            let line_start = self.text[..offset].rfind('\n').map_or(0, |i| i + 1);
            let starts_line = self.text[line_start..offset].trim().is_empty();
            if next > start
                && next >= self.pos
                && (braces.is_empty()
                    || (offset == line_start && braces.iter().all(|open| unmatched.contains(open))))
                && starts_line
                && (self.starts_item(next) || self.recovery_item(next))
            {
                // @ref LLP 0007#architecture — one broken item cannot hide its neighbors.
                if let Some(open) = braces.first() {
                    self.diags.push(
                        Diagnostic::error(
                            "E_UNEXPECTED_TOKEN",
                            self.tokens[*open].span,
                            "unclosed `{` before next item",
                        )
                        .with_related(token.span, "parsing resumes at this item")
                        .needs_intent("close the preceding item before this declaration"),
                    );
                }
                self.pos = next;
                return;
            }
            match token.kind {
                TokenKind::Punct(Punct::LBrace) => braces.push(next),
                TokenKind::Punct(Punct::RBrace) => {
                    braces.pop();
                }
                _ => {}
            }
            next += 1;
        }
        self.pos = self.tokens.len() - 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prelude_parses() {
        let mut d = Diagnostics::new();
        let (file, next) = parse_file(
            FileId(0),
            include_str!("../../../std/prelude.lsr"),
            100,
            &mut d,
        );
        assert!(d.items.is_empty(), "{:#?}", d.items);
        assert!(file.items.len() > 30);
        assert!(next > 1000);
    }

    #[test]
    fn recovers_at_item_boundaries() {
        let src = "fn broken(123) {}\nfn good() { 1 }\nconst BAD = )\nconst OK = 2\ntype Wrong = [no]u8\n";
        let mut d = Diagnostics::new();
        let (file, _) = parse_file(FileId(0), src, 0, &mut d);
        assert_eq!(d.error_count(), 3, "{d:?}");
        assert_eq!(file.items.len(), 2);
        assert_eq!(file.items[0].name().unwrap().name, "good");
        assert_eq!(file.items[1].name().unwrap().name, "OK");
    }
}

#[cfg(test)]
mod syntax_tests;

#[cfg(test)]
mod spec_tests;

#[cfg(test)]
mod review_tests;

#[cfg(test)]
mod pass2_tests;

#[cfg(test)]
mod record_update_tests;

#[cfg(test)]
mod divergence_tests;
