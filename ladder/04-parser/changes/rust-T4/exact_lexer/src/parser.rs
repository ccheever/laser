//! A parser for one `fn` declaration and its expression language, plus name
//! resolution and the JSON dump the goldens compare against.

use crate::{lex, parse_number, template_close, unescape, Kind, LexError, Tok, ESCAPES, PUNCTS};
use std::io::{self, Write};

#[derive(Debug, Clone, PartialEq)]
pub struct SyntaxError {
    pub id: String,
    pub message: String,
    pub line: u32,
    pub col: u32,
}

impl From<LexError> for SyntaxError {
    fn from(e: LexError) -> Self {
        SyntaxError {
            id: e.id,
            message: e.message,
            line: e.line,
            col: e.col,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Span {
    pub line: u32,
    pub col: u32,
    pub end_col: u32,
}

impl From<&Tok> for Span {
    fn from(token: &Tok) -> Span {
        Span {
            line: token.line,
            col: token.col,
            end_col: token.end_col,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Named(String),
    Option(Box<Type>),
    List(Box<Type>),
    Enum(Vec<String>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    pub name: String,
    pub ty: Type,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FnDecl<'a> {
    /// The source every `Text` slices.
    pub src: &'a str,
    pub name: String,
    pub params: Vec<Param>,
    pub ret: Type,
    pub body: Id,
    /// Every expression node; an `Id` indexes here.
    pub nodes: Vec<Expr>,
    /// The children of lists, calls and templates, as `Run`s.
    pub kids: Vec<Id>,
    /// The parameter names of arrows, as `Run`s.
    pub names: Vec<Text>,
}

impl<'a> FnDecl<'a> {
    pub fn text(&self, t: Text) -> &'a str {
        &self.src[t.start as usize..t.end as usize]
    }

    pub fn node(&self, id: Id) -> &Expr {
        &self.nodes[id as usize]
    }

    pub fn kids(&self, run: Run) -> &[Id] {
        &self.kids[run.start as usize..run.end as usize]
    }

    pub fn names(&self, run: Run) -> &[Text] {
        &self.names[run.start as usize..run.end as usize]
    }
}

/// An expression node's index in `FnDecl::nodes`.
pub type Id = u32;

/// The source text `start..end`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Text {
    pub start: u32,
    pub end: u32,
}

/// The entries `start..end` of `FnDecl::kids` (or `FnDecl::names`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Run {
    pub start: u32,
    pub end: u32,
}

impl Run {
    pub fn len(&self) -> usize {
        (self.end - self.start) as usize
    }

    pub fn is_empty(&self) -> bool {
        self.start == self.end
    }
}

/// The operators; `Unary` and `Binary` hold an index here.
pub const OPS: [&str; 14] = [
    "||", "&&", "==", "!=", "<", "<=", ">", ">=", "+", "-", "*", "/", "%", "!",
];
const OP_MINUS: u8 = 9;
const OP_NOT: u8 = 13;

#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    /// The literal as written.
    Number(Text),
    /// The raw text between the quotes, escapes undecoded (or a hex color).
    Str(Text),
    Bool(bool),
    None,
    Some(Id),
    List(Run),
    Ident(Text),
    Member {
        obj: Id,
        field: Text,
    },
    Call {
        name: Text,
        args: Run,
    },
    Named {
        name: Text,
        e: Id,
    },
    Unary {
        op: u8,
        e: Id,
    },
    Binary {
        op: u8,
        l: Id,
        r: Id,
    },
    Ternary {
        c: Id,
        a: Id,
        b: Id,
    },
    Match {
        subject: Id,
        var: Text,
        some: Id,
        none: Id,
    },
    Arrow {
        /// A run of `FnDecl::names`.
        params: Run,
        body: Id,
    },
    /// Its parts, in order: `TemplateText` nodes and the holes' expressions.
    Template(Run),
    /// A template's text between holes, raw, escapes undecoded.
    TemplateText(Text),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

/// One identifier reference and the span of the binder it resolves to
/// (`None` when the name is free).
#[derive(Debug, Clone, PartialEq)]
pub struct Ref {
    pub name: String,
    pub span: Span,
    pub to: Option<Span>,
}

const METHODS: [&str; 17] = [
    "isEmpty",
    "toString",
    "includes",
    "startsWith",
    "endsWith",
    "trim",
    "toLowerCase",
    "slice",
    "concat",
    "indexOf",
    "split",
    "replaceAll",
    "at",
    "map",
    "filter",
    "join",
    "toFixed",
];
const LITERALS: [&str; 4] = ["true", "false", "none", "some"];
const KEYWORDS: [&str; 12] = [
    "when", "if", "else", "for", "in", "match", "case", "as", "fn", "and", "or", "not",
];
const MAX_DEPTH: usize = 100;
/// How far the parser may recurse before giving up, so the stack stays bounded.
/// The tree's depth is checked once it is built; this only leaves that check room
/// (parentheses nest without adding depth). An unoptimized build in a 2 MiB test
/// thread overflows near 130 nested `match`es, the costliest level.
const MAX_NESTING: usize = MAX_DEPTH + MAX_DEPTH / 5;
const DEPTH_MESSAGE: &str =
    "this expression is more than 100 operations deep: split it into `derive`s";
const OPTION_HINT: &str = "absence is an option, so `x ?? d` is `match x { case some(v) => v, case none => d }` and `x?.f` is `match x { case some(v) => some(v.f), case none => none }`";

fn is_reserved(word: &str) -> bool {
    LITERALS.contains(&word) || KEYWORDS.contains(&word)
}

fn refusal(id: &str, message: impl Into<String>, at: impl Into<Span>) -> SyntaxError {
    let at = at.into();
    SyntaxError {
        id: id.into(),
        message: message.into(),
        line: at.line,
        col: at.col,
    }
}

fn keyword_as_name(word: &str, at: impl Into<Span>) -> SyntaxError {
    let why = if LITERALS.contains(&word) {
        " (it is a literal)"
    } else {
        ""
    };
    refusal(
        "syntax-keyword-as-value",
        format!("`{word}` is reserved in Contract{why}, so it names no shape or function"),
        at,
    )
}

fn keyword_as_value(word: &str, at: impl Into<Span>) -> SyntaxError {
    refusal(
        "syntax-keyword-as-value",
        format!("`{word}` is reserved in Contract (it shapes an expression), so it is not a value"),
        at,
    )
}

fn punct_is(token: &Tok, p: &str) -> bool {
    token.punct() == Some(p)
}

fn text_of(t: &Tok) -> Text {
    Text {
        start: t.start,
        end: t.end,
    }
}

type PResult<T> = Result<T, SyntaxError>;

struct Parser<'a> {
    src: &'a str,
    tokens: Vec<Tok>,
    pos: usize,
    nesting: usize,
    nodes: Vec<Expr>,
    kids: Vec<Id>,
    names: Vec<Text>,
    /// The children of the lists, calls and templates being parsed, innermost
    /// last; each moves its own to `kids` when it closes.
    pending: Vec<Id>,
}

impl<'a> Parser<'a> {
    fn text(&self, token: &Tok) -> &'a str {
        &self.src[token.start as usize..token.end as usize]
    }

    fn ident_is(&self, token: &Tok, word: &str) -> bool {
        token.kind == Kind::Ident && self.text(token) == word
    }

    fn describe(&self, token: &Tok) -> String {
        match token.kind {
            Kind::Ident | Kind::Punct(_) => format!("`{}`", self.text(token)),
            Kind::Number => format!("number {}", parse_number(self.text(token))),
            Kind::Str => "a string".into(),
            Kind::Template => "a template".into(),
            Kind::Newline => "end of line".into(),
            Kind::Indent | Kind::Dedent => "an indented line".into(),
            Kind::Eof => "the end of the file".into(),
        }
    }

    fn binary_op(&self, token: &Tok) -> Option<(u8, u8)> {
        let text = match token.kind {
            Kind::Punct(i) => PUNCTS[i as usize],
            Kind::Ident => self.text(token),
            _ => return None,
        };
        Some(match text {
            "||" | "or" => (0, 1),
            "&&" | "and" => (1, 2),
            "==" => (2, 3),
            "!=" => (3, 3),
            "<" => (4, 4),
            "<=" => (5, 4),
            ">" => (6, 4),
            ">=" => (7, 4),
            "+" => (8, 5),
            "-" => (9, 5),
            "*" => (10, 6),
            "/" => (11, 6),
            "%" => (12, 6),
            _ => return None,
        })
    }

    fn push(&mut self, kind: ExprKind, span: Span) -> Id {
        let id = self.nodes.len() as Id;
        self.nodes.push(Expr { kind, span });
        id
    }

    /// Moves the pending children from `mark` on into `kids`.
    fn close_run(&mut self, mark: usize) -> Run {
        let start = self.kids.len() as u32;
        self.kids.extend(self.pending.drain(mark..));
        Run {
            start,
            end: self.kids.len() as u32,
        }
    }

    fn peek(&self) -> &Tok {
        self.peek_at(0)
    }

    fn peek_at(&self, offset: usize) -> &Tok {
        let last = self.tokens.len() - 1;
        &self.tokens[(self.pos + offset).min(last)]
    }

    /// Consumes the current token (never past `Eof`) and returns its span.
    fn advance(&mut self) -> Span {
        let span = Span::from(self.peek());
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
        span
    }

    fn expected(&self, what: &str) -> SyntaxError {
        let token = self.peek();
        refusal(
            "syntax-expected",
            format!("expected {what}, found {}", self.describe(token)),
            token,
        )
    }

    fn expect_punct(&mut self, p: &str) -> PResult<Span> {
        if punct_is(self.peek(), p) {
            Ok(self.advance())
        } else {
            Err(self.expected(&format!("`{p}`")))
        }
    }

    fn expect_word(&mut self, word: &str) -> PResult<Span> {
        if self.ident_is(self.peek(), word) {
            Ok(self.advance())
        } else {
            Err(self.expected(&format!("`{word}`")))
        }
    }

    /// An identifier that is not a reserved word, as a binder or a name.
    fn expect_name(&mut self, what: &str) -> PResult<(Text, Span)> {
        let token = *self.peek();
        match token.kind {
            Kind::Ident if is_reserved(self.text(&token)) => {
                Err(keyword_as_name(self.text(&token), &token))
            }
            Kind::Ident => Ok((text_of(&token), self.advance())),
            _ => Err(self.expected(what)),
        }
    }

    /// The `(` that begins a call must follow its name (at `offset`) on the same line.
    fn call_paren_follows(&self, offset: usize) -> bool {
        let name = self.peek_at(offset);
        let next = self.peek_at(offset + 1);
        punct_is(next, "(") && next.line == name.line
    }

    /// Enters one level of recursion, refusing past `MAX_NESTING`.
    fn deeper(&mut self) -> PResult<()> {
        self.nesting += 1;
        if self.nesting > MAX_NESTING {
            return Err(refusal(
                "syntax-expression-depth",
                DEPTH_MESSAGE,
                self.peek(),
            ));
        }
        Ok(())
    }

    fn parse_decl(mut self) -> PResult<FnDecl<'a>> {
        self.expect_word("fn")?;
        let (name, _) = self.expect_name("the function's name")?;
        self.expect_punct("(")?;
        let mut params: Vec<Param> = Vec::new();
        while !punct_is(self.peek(), ")") {
            let (pname, span) = self.expect_name("a parameter name")?;
            let pname = self.src[pname.start as usize..pname.end as usize].to_string();
            if let Some(first) = params.iter().find(|p| p.name == pname) {
                return Err(refusal(
                    "syntax-duplicate-declaration",
                    format!(
                        "function parameter `{pname}` is declared twice; first declared at {}:{}",
                        first.span.line, first.span.col
                    ),
                    span,
                ));
            }
            self.expect_punct(":")?;
            let ty = self.parse_type()?;
            params.push(Param {
                name: pname,
                ty,
                span,
            });
            if punct_is(self.peek(), ",") {
                self.advance();
            } else if !punct_is(self.peek(), ")") {
                return Err(self.expected("`,` or `)` in the parameters"));
            }
        }
        self.advance();
        self.expect_punct(":")?;
        let ret = self.parse_type()?;
        self.expect_punct("=")?;
        let body = self.parse_expr()?;
        check_depth(&self.nodes, &self.kids, body)?;
        if !matches!(self.peek().kind, Kind::Newline | Kind::Eof) {
            return Err(self.expected("the end of the line after the function's body"));
        }
        self.advance();
        while matches!(self.peek().kind, Kind::Dedent) {
            self.advance();
        }
        if !matches!(self.peek().kind, Kind::Eof) {
            return Err(self.expected("the end of the declaration"));
        }
        Ok(FnDecl {
            src: self.src,
            name: self.src[name.start as usize..name.end as usize].to_string(),
            params,
            ret,
            body,
            nodes: self.nodes,
            kids: self.kids,
            names: self.names,
        })
    }

    fn parse_type(&mut self) -> PResult<Type> {
        let token = *self.peek();
        if token.kind != Kind::Ident {
            return Err(self.expected("a type"));
        }
        let name = self.text(&token);
        let span = self.advance();
        let mut ty = match name {
            "option" if punct_is(self.peek(), "<") => {
                self.advance();
                let inner = self.parse_type()?;
                self.expect_punct(">")?;
                Type::Option(Box::new(inner))
            }
            "list" if punct_is(self.peek(), "<") => {
                return Err(refusal(
                    "syntax-list-type",
                    "write `T[]`: a list type is `T[]`, as in TypeScript",
                    span,
                ));
            }
            "enum" if punct_is(self.peek(), "<") => {
                self.advance();
                let mut cases = Vec::new();
                loop {
                    let token = *self.peek();
                    match token.kind {
                        Kind::Str => {
                            cases.push(unescape(self.text(&token)));
                            self.advance();
                        }
                        _ => return Err(self.expected("a string naming an enum case")),
                    }
                    if punct_is(self.peek(), ",") {
                        self.advance();
                    } else {
                        break;
                    }
                }
                self.expect_punct(">")?;
                Type::Enum(cases)
            }
            _ => Type::Named(name.to_string()),
        };
        while punct_is(self.peek(), "[") && punct_is(self.peek_at(1), "]") {
            self.pos += 2;
            ty = Type::List(Box::new(ty));
        }
        Ok(ty)
    }

    fn parse_expr(&mut self) -> PResult<Id> {
        self.deeper()?;
        let c = self.parse_binary(1)?;
        let result = if punct_is(self.peek(), "?") {
            self.advance();
            let next = *self.peek();
            if punct_is(&next, "?") || punct_is(&next, ".") {
                let idiom = if punct_is(&next, "?") { "??" } else { "?." };
                return Err(refusal(
                    "syntax-refused-idiom",
                    format!("Contract has no `{idiom}`: {OPTION_HINT}"),
                    &next,
                ));
            }
            let a = self.parse_expr()?;
            if !punct_is(self.peek(), ":") {
                let after = self.tokens[self.pos..]
                    .iter()
                    .skip(1)
                    .find(|t| !matches!(t.kind, Kind::Indent | Kind::Dedent));
                if matches!(self.peek().kind, Kind::Newline)
                    && after.is_some_and(|t| punct_is(t, ":"))
                {
                    return Err(refusal(
                        "syntax-expected",
                        "the ternary's `:` is on the next line, and a line ends an expression outside brackets: wrap the whole ternary in parentheses, as in `let label = (done\n      ? \"Done\"\n      : \"Open\")`",
                        self.peek(),
                    ));
                }
                return Err(self.expected("the ternary's `:`"));
            }
            self.advance();
            let b = self.parse_expr()?;
            let span = self.nodes[c as usize].span;
            self.push(ExprKind::Ternary { c, a, b }, span)
        } else {
            c
        };
        self.nesting -= 1;
        Ok(result)
    }

    fn parse_binary(&mut self, min: u8) -> PResult<Id> {
        let mut left = self.parse_unary()?;
        while let Some((op, prec)) = self.binary_op(self.peek()) {
            if prec < min {
                break;
            }
            self.advance();
            if (op == 2 || op == 3) && punct_is(self.peek(), "=") {
                let (bad, good) = if op == 2 {
                    ("===", "==")
                } else {
                    ("!==", "!=")
                };
                return Err(refusal(
                    "syntax-refused-idiom",
                    format!("Contract has no `{bad}`: write `{good}`, which compares lists and records by value"),
                    self.peek(),
                ));
            }
            let right = self.parse_binary(prec + 1)?;
            let span = self.nodes[left as usize].span;
            left = self.push(
                ExprKind::Binary {
                    op,
                    l: left,
                    r: right,
                },
                span,
            );
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> PResult<Id> {
        let token = self.peek();
        let op = if punct_is(token, "-") {
            OP_MINUS
        } else if punct_is(token, "!") || self.ident_is(token, "not") {
            OP_NOT
        } else {
            return self.parse_postfix();
        };
        let span = self.advance();
        self.deeper()?;
        let e = self.parse_unary()?;
        self.nesting -= 1;
        Ok(self.push(ExprKind::Unary { op, e }, span))
    }

    fn parse_postfix(&mut self) -> PResult<Id> {
        let mut e = self.parse_primary()?;
        loop {
            let token = *self.peek();
            if punct_is(&token, ".") {
                let field_token = *self.peek_at(1);
                if field_token.kind != Kind::Ident {
                    self.advance();
                    return Err(self.expected("a field name after `.`"));
                }
                let field = text_of(&field_token);
                let field_name = self.text(&field_token);
                let calls = self.call_paren_follows(1);
                self.advance();
                let name = self.advance();
                let kind = if field_name == "length" {
                    let start = self.kids.len() as u32;
                    self.kids.push(e);
                    ExprKind::Call {
                        name: field,
                        args: Run {
                            start,
                            end: start + 1,
                        },
                    }
                } else if calls {
                    if !METHODS.contains(&field_name) {
                        let field = field_name;
                        return Err(refusal(
                            "syntax-method-call",
                            format!("`.{field}(…)` is a method call: `.` reads a record's field, and `{field}` is not one of the methods Contract has (`contract vocab {field}` says what is)"),
                            name,
                        ));
                    }
                    let mark = self.pending.len();
                    self.pending.push(e);
                    let args = self.parse_args(mark)?;
                    ExprKind::Call { name: field, args }
                } else {
                    ExprKind::Member { obj: e, field }
                };
                e = self.push(kind, name);
            } else if punct_is(&token, "[") {
                let prev = &self.tokens[self.pos - 1];
                if token.line == prev.line && token.col == prev.end_col {
                    return Err(refusal("syntax-refused-idiom", "Contract has no `xs[i]`: write `xs.at(i)`, an option (`none` past the end; a negative index counts from the end, unlike `xs[i]`); for text, `s.slice(i, i + 1)`", &token));
                }
                break;
            } else {
                break;
            }
        }
        Ok(e)
    }

    /// Arguments after a call's name: `(` already next, through the closing `)`.
    /// They follow the pending children from `mark` on, and the run holds both.
    fn parse_args(&mut self, mark: usize) -> PResult<Run> {
        self.advance();
        while !punct_is(self.peek(), ")") {
            let token = *self.peek();
            let arg = if token.kind == Kind::Ident
                && punct_is(self.peek_at(1), "=")
                && !is_reserved(self.text(&token))
            {
                let name = text_of(&token);
                let span = self.advance();
                self.advance();
                let e = self.parse_expr()?;
                self.push(ExprKind::Named { name, e }, span)
            } else {
                self.parse_expr()?
            };
            self.pending.push(arg);
            if punct_is(self.peek(), ",") {
                self.advance();
            } else if !punct_is(self.peek(), ")") {
                return Err(self.expected("`,` or `)` in the arguments"));
            }
        }
        self.advance();
        Ok(self.close_run(mark))
    }

    fn is_param(&self, token: &Tok) -> bool {
        token.kind == Kind::Ident && !is_reserved(self.text(token))
    }

    /// How many tokens an arrow's parameters take, through its `=>`, if an
    /// arrow starts here.
    fn arrow_params(&self) -> Option<usize> {
        let first = self.peek();
        if self.is_param(first) {
            return punct_is(self.peek_at(1), "=>").then_some(2);
        }
        if !punct_is(first, "(") {
            return None;
        }
        let mut offset = 1;
        if !punct_is(self.peek_at(offset), ")") {
            loop {
                if !self.is_param(self.peek_at(offset)) {
                    return None;
                }
                offset += 1;
                let sep = self.peek_at(offset);
                offset += 1;
                if punct_is(sep, ")") {
                    break;
                }
                if !punct_is(sep, ",") {
                    return None;
                }
            }
        } else {
            offset += 1;
        }
        punct_is(self.peek_at(offset), "=>").then_some(offset + 1)
    }

    fn parse_arrow(&mut self, skip: usize) -> PResult<Id> {
        let span = Span::from(self.peek());
        let start = self.names.len() as u32;
        // The parameters are the only identifiers before the `=>`.
        for token in &self.tokens[self.pos..self.pos + skip] {
            if token.kind == Kind::Ident {
                self.names.push(text_of(token));
            }
        }
        let params = Run {
            start,
            end: self.names.len() as u32,
        };
        self.pos += skip;
        let body = self.parse_expr()?;
        let node = &self.nodes[body as usize];
        if let ExprKind::Ident(name) = node.kind {
            let next = self.peek();
            if !punct_is(next, ",") && !punct_is(next, ")") {
                let name = &self.src[name.start as usize..name.end as usize];
                return Err(SyntaxError {
                    id: "syntax-callback-view".into(),
                    message: format!("a callback's body is the bare name `{name}` followed by {}: a callback returns a value, so pass the function by name or write the call it makes", self.describe(next)),
                    line: node.span.line,
                    col: node.span.col,
                });
            }
        }
        Ok(self.push(ExprKind::Arrow { params, body }, span))
    }

    fn parse_primary(&mut self) -> PResult<Id> {
        if let Some(skip) = self.arrow_params() {
            return self.parse_arrow(skip);
        }
        let token = *self.peek();
        let span = Span::from(&token);
        let kind = match token.kind {
            Kind::Number => ExprKind::Number(text_of(&token)),
            Kind::Str => ExprKind::Str(text_of(&token)),
            Kind::Template => {
                let parts = self.parse_template(&token, span)?;
                self.advance();
                return Ok(self.push(ExprKind::Template(parts), span));
            }
            Kind::Punct(i) => match PUNCTS[i as usize] {
                "(" => {
                    self.advance();
                    let e = self.parse_expr()?;
                    self.expect_punct(")")?;
                    return Ok(e);
                }
                "[" => return self.parse_list(),
                "{" => return Err(refusal("syntax-expected-expression", "expected an expression, found `{`; Contract has no `{…}`: a handler names an action (`press=add`, `press=add(item)`) and a value is written directly (`width=10`)", span)),
                "." if punct_is(self.peek_at(1), ".") && punct_is(self.peek_at(2), ".") => {
                    return Err(refusal(
                        "syntax-refused-idiom",
                        "Contract has no spread: write `xs.concat([x])` for `[...xs, x]`",
                        span,
                    ))
                }
                _ => return Err(self.expected_expression()),
            },
            Kind::Ident => {
                let word = self.text(&token);
                let calls = self.call_paren_follows(0);
                match word {
                    "some" if calls => return self.parse_some(),
                    "true" | "false" | "none" if calls => return Err(keyword_as_name(word, span)),
                    "true" => ExprKind::Bool(true),
                    "false" => ExprKind::Bool(false),
                    "none" => ExprKind::None,
                    "match" => return self.parse_match(),
                    w if is_reserved(w) => return Err(keyword_as_value(w, span)),
                    _ if calls => return self.parse_call(text_of(&token), span),
                    _ => ExprKind::Ident(text_of(&token)),
                }
            }
            _ => return Err(self.expected_expression()),
        };
        self.advance();
        Ok(self.push(kind, span))
    }

    fn expected_expression(&self) -> SyntaxError {
        let token = self.peek();
        refusal(
            "syntax-expected-expression",
            format!("expected an expression, found {}", self.describe(token)),
            token,
        )
    }

    /// A call `name(args)`, with the name (at `span`) current and `(` next.
    fn parse_call(&mut self, name: Text, span: Span) -> PResult<Id> {
        self.advance();
        let mark = self.pending.len();
        let args = self.parse_args(mark)?;
        let name_text = &self.src[name.start as usize..name.end as usize];
        let is_method = name_text == "length" || METHODS.contains(&name_text);
        if is_method && !args.is_empty() {
            let name = name_text;
            let first = self.kids[args.start as usize];
            let receiver = match self.nodes[first as usize].kind {
                ExprKind::Ident(r) => &self.src[r.start as usize..r.end as usize],
                _ => "x",
            };
            let form = if name == "length" {
                format!("{receiver}.length")
            } else if args.len() > 1 {
                format!("{receiver}.{name}(…)")
            } else {
                format!("{receiver}.{name}()")
            };
            return Err(refusal(
                "syntax-method-form",
                format!("write `{form}`: `{name}` is called on its value, as the web's method is"),
                span,
            ));
        }
        Ok(self.push(ExprKind::Call { name, args }, span))
    }

    fn parse_some(&mut self) -> PResult<Id> {
        let span = self.advance();
        self.advance();
        let e = self.parse_expr()?;
        if punct_is(self.peek(), ",") {
            return Err(refusal("syntax-refused-idiom", "`some(x)` makes an option; `some` is refused (LLP 1017.003: lists have `map`, `filter`, `join`, `concat`, `slice`, `includes` and `indexOf`): write `xs.map(x => …).includes(true)`, or compute it in the data source and hand the view the result", self.peek()));
        }
        self.expect_punct(")")?;
        Ok(self.push(ExprKind::Some(e), span))
    }

    fn parse_list(&mut self) -> PResult<Id> {
        let span = self.advance();
        let mark = self.pending.len();
        while !punct_is(self.peek(), "]") {
            let item = self.parse_expr()?;
            self.pending.push(item);
            if punct_is(self.peek(), ",") {
                self.advance();
            } else if !punct_is(self.peek(), "]") {
                return Err(self.expected("`,` or `]` in a list"));
            }
        }
        self.advance();
        let items = self.close_run(mark);
        Ok(self.push(ExprKind::List(items), span))
    }

    fn parse_match(&mut self) -> PResult<Id> {
        let span = self.advance();
        let subject = self.parse_expr()?;
        self.expect_punct("{")?;
        self.expect_word("case")?;
        self.expect_word("some")?;
        self.expect_punct("(")?;
        let (var, _) = self.expect_name("the name `some` binds")?;
        self.expect_punct(")")?;
        self.expect_punct("=>")?;
        let some = self.parse_expr()?;
        self.expect_punct(",")?;
        self.expect_word("case")?;
        self.expect_word("none")?;
        self.expect_punct("=>")?;
        let none = self.parse_expr()?;
        if punct_is(self.peek(), ",") {
            self.advance();
        }
        self.expect_punct("}")?;
        Ok(self.push(
            ExprKind::Match {
                subject,
                var,
                some,
                none,
            },
            span,
        ))
    }

    /// Splits a template's raw text into text and parsed `${…}` holes,
    /// refusing a bad escape in the text.
    fn parse_template(&mut self, token: &Tok, span: Span) -> PResult<Run> {
        let raw = self.text(token);
        let raw_start = token.start;
        let bytes = raw.as_bytes();
        // Column of raw[0]: just past the opening backtick.
        let base = span.col + 1;
        let at = |offset: usize| Span {
            col: base + offset as u32,
            ..span
        };
        let mark = self.pending.len();
        let text_part = |this: &mut Self, from: usize, to: usize| {
            if to > from {
                let text = Text {
                    start: raw_start + from as u32,
                    end: raw_start + to as u32,
                };
                let id = this.push(ExprKind::TemplateText(text), span);
                this.pending.push(id);
            }
        };
        let mut text_start = 0;
        let mut pos = 0;
        while pos < bytes.len() {
            match bytes[pos] {
                b'\\' => {
                    let escaped = raw[pos + 1..].chars().next().unwrap_or('\\');
                    if !matches!(escaped, 'n' | 't' | '"' | '\\' | '`' | '$') {
                        return Err(refusal(
                            "syntax-bad-escape",
                            format!("unknown escape `\\{escaped}`; {ESCAPES}"),
                            at(pos),
                        ));
                    }
                    pos += 1 + escaped.len_utf8();
                }
                b'$' if bytes.get(pos + 1) == Some(&b'{') => {
                    text_part(self, text_start, pos);
                    let start = pos + 2;
                    let Some(end) = template_close(bytes, start, vec![Some(1)]) else {
                        return Err(refusal(
                            "syntax-unterminated-template-expr",
                            "the template's `${` never closes with `}`",
                            at(pos),
                        ));
                    };
                    let expr = self.parse_hole(
                        raw_start as usize + start,
                        raw_start as usize + end,
                        span.line,
                        base + start as u32,
                    )?;
                    self.pending.push(expr);
                    pos = end + 1;
                    text_start = pos;
                }
                _ => pos += 1,
            }
        }
        text_part(self, text_start, bytes.len());
        Ok(self.close_run(mark))
    }

    /// Lexes and parses the template hole `src[start..end]` on its own,
    /// shifted to `line:col`.
    fn parse_hole(&mut self, start: usize, end: usize, line: u32, col: u32) -> PResult<Id> {
        let shift = col - 1;
        let mut tokens = lex(&self.src[start..end], start).map_err(|errors| {
            let mut e = SyntaxError::from(errors.into_iter().next().expect("a refusal"));
            e.line = line;
            e.col += shift;
            e
        })?;
        tokens.retain(|t| !matches!(t.kind, Kind::Indent | Kind::Dedent));
        for t in &mut tokens {
            t.line = line;
            t.col += shift;
            t.end_col += shift;
        }
        let outer = std::mem::replace(&mut self.tokens, tokens);
        let outer_pos = std::mem::replace(&mut self.pos, 0);
        let outer_nesting = self.nesting;
        let result = self.parse_hole_expr();
        self.tokens = outer;
        self.pos = outer_pos;
        self.nesting = outer_nesting;
        result
    }

    fn parse_hole_expr(&mut self) -> PResult<Id> {
        let e = self.parse_expr()?;
        let next = self.peek();
        if !matches!(next.kind, Kind::Newline | Kind::Eof) {
            return Err(refusal(
                "syntax-template-expr",
                format!(
                    "a template's `${{…}}` holds one expression, but {} follows it",
                    self.describe(next)
                ),
                next,
            ));
        }
        Ok(e)
    }
}

pub fn parse_fn(src: &str) -> Result<FnDecl<'_>, Vec<SyntaxError>> {
    let tokens = lex(src, 0).map_err(|errors| {
        errors
            .into_iter()
            .map(SyntaxError::from)
            .collect::<Vec<_>>()
    })?;
    // Reserving past what is used costs no memory until it is touched.
    let parser = Parser {
        src,
        tokens,
        pos: 0,
        nesting: 0,
        nodes: Vec::with_capacity(src.len() / 4 + 16),
        kids: Vec::with_capacity(src.len() / 8 + 16),
        names: Vec::new(),
        pending: Vec::new(),
    };
    parser.parse_decl().map_err(|e| vec![e])
}

/// The depth of `id`'s tree: a leaf is 1 and an operation one more than its
/// deepest child. Refuses at the first node deeper than `MAX_DEPTH`.
fn check_depth(nodes: &[Expr], kids: &[Id], id: Id) -> PResult<usize> {
    let e = &nodes[id as usize];
    let run = |r: Run| &kids[r.start as usize..r.end as usize];
    let children = match e.kind {
        ExprKind::Number(_)
        | ExprKind::Str(_)
        | ExprKind::Bool(_)
        | ExprKind::None
        | ExprKind::Ident(_) => return Ok(1),
        // A template's text adds nothing to its depth.
        ExprKind::TemplateText(_) => return Ok(0),
        // A named argument only labels its value.
        ExprKind::Named { e, .. } => return check_depth(nodes, kids, e),
        ExprKind::Some(inner)
        | ExprKind::Member { obj: inner, .. }
        | ExprKind::Unary { e: inner, .. }
        | ExprKind::Arrow { body: inner, .. } => check_depth(nodes, kids, inner)?,
        ExprKind::List(items) | ExprKind::Call { args: items, .. } | ExprKind::Template(items) => {
            deepest(nodes, kids, run(items))?
        }
        ExprKind::Binary { l, r, .. } => deepest(nodes, kids, &[l, r])?,
        ExprKind::Ternary { c, a, b } => deepest(nodes, kids, &[c, a, b])?,
        ExprKind::Match {
            subject,
            some,
            none,
            ..
        } => deepest(nodes, kids, &[subject, some, none])?,
    };
    let depth = children + 1;
    if depth > MAX_DEPTH {
        return Err(refusal("syntax-expression-depth", DEPTH_MESSAGE, e.span));
    }
    Ok(depth)
}

/// The greatest depth among `items`, or 0 when there are none.
fn deepest(nodes: &[Expr], kids: &[Id], items: &[Id]) -> PResult<usize> {
    items
        .iter()
        .try_fold(0, |max, &item| Ok(max.max(check_depth(nodes, kids, item)?)))
}

/// Every identifier reference in `decl`'s body, in printing order.
pub fn resolve(decl: &FnDecl) -> Vec<Ref> {
    let mut refs = Vec::new();
    each_ref(decl, |name, span, to| {
        refs.push(Ref {
            name: name.to_string(),
            span,
            to,
        })
    });
    refs
}

/// Calls `f` with every identifier reference in `decl`'s body, in printing
/// order: its name, its span and its binder's span.
fn each_ref<'d>(decl: &'d FnDecl, mut f: impl FnMut(&'d str, Span, Option<Span>)) {
    let mut scope: Vec<(&str, Span)> = decl
        .params
        .iter()
        .map(|p| (p.name.as_str(), p.span))
        .collect();
    refs_in(decl, decl.body, &mut scope, &mut f);
}

fn refs_in<'d>(
    d: &'d FnDecl,
    id: Id,
    scope: &mut Vec<(&'d str, Span)>,
    f: &mut impl FnMut(&'d str, Span, Option<Span>),
) {
    let e = d.node(id);
    match e.kind {
        ExprKind::Number(_)
        | ExprKind::Str(_)
        | ExprKind::Bool(_)
        | ExprKind::None
        | ExprKind::TemplateText(_) => {}
        ExprKind::Ident(name) => {
            let name = d.text(name);
            let to = scope.iter().rev().find(|(n, _)| *n == name).map(|(_, s)| *s);
            f(name, e.span, to);
        }
        ExprKind::Some(inner)
        | ExprKind::Member { obj: inner, .. }
        | ExprKind::Named { e: inner, .. }
        | ExprKind::Unary { e: inner, .. } => refs_in(d, inner, scope, f),
        ExprKind::List(items) | ExprKind::Call { args: items, .. } | ExprKind::Template(items) => {
            for &item in d.kids(items) {
                refs_in(d, item, scope, f);
            }
        }
        ExprKind::Binary { l, r, .. } => {
            refs_in(d, l, scope, f);
            refs_in(d, r, scope, f);
        }
        ExprKind::Ternary { c, a, b } => {
            refs_in(d, c, scope, f);
            refs_in(d, a, scope, f);
            refs_in(d, b, scope, f);
        }
        ExprKind::Match {
            subject,
            var,
            some,
            none,
        } => {
            refs_in(d, subject, scope, f);
            scope.push((d.text(var), e.span));
            refs_in(d, some, scope, f);
            scope.pop();
            refs_in(d, none, scope, f);
        }
        ExprKind::Arrow { params, body } => {
            let outer = scope.len();
            scope.extend(d.names(params).iter().map(|&p| (d.text(p), e.span)));
            refs_in(d, body, scope, f);
            scope.truncate(outer);
        }
    }
}

/// When the buffer holds this much, a streaming dump writes it out.
const FLUSH_AT: usize = 1 << 16;

/// The JSON being built: whole in `buf`, or streamed through `sink`.
struct Out<'w> {
    buf: Vec<u8>,
    sink: Option<&'w mut dyn Write>,
    result: io::Result<()>,
}

impl Out<'_> {
    fn str(&mut self, s: &str) {
        self.buf.extend_from_slice(s.as_bytes());
    }

    fn byte(&mut self, b: u8) {
        self.buf.push(b);
    }

    fn u32(&mut self, mut n: u32) {
        let mut digits = [0u8; 10];
        let mut i = digits.len();
        loop {
            i -= 1;
            digits[i] = b'0' + (n % 10) as u8;
            n /= 10;
            if n == 0 {
                break;
            }
        }
        self.buf.extend_from_slice(&digits[i..]);
    }

    /// The number written as `raw`, as `f64`'s `Display` prints it.
    fn number(&mut self, raw: &str) {
        let digits = raw.trim_start_matches('0');
        if raw.bytes().all(|b| b.is_ascii_digit()) && digits.len() <= 15 {
            // A whole number below 10^15 is exact and prints as its digits.
            self.str(if digits.is_empty() { "0" } else { digits });
        } else {
            write!(self.buf, "{}", parse_number(raw)).unwrap();
        }
    }

    fn quoted(&mut self, text: &str) {
        self.byte(b'"');
        let bytes = text.as_bytes();
        let mut run = 0;
        for (i, &b) in bytes.iter().enumerate() {
            if b >= b' ' && b != b'"' && b != b'\\' {
                continue;
            }
            self.buf.extend_from_slice(&bytes[run..i]);
            run = i + 1;
            match b {
                b'"' => self.str("\\\""),
                b'\\' => self.str("\\\\"),
                b'\n' => self.str("\\n"),
                b'\t' => self.str("\\t"),
                b'\r' => self.str("\\r"),
                0x08 => self.str("\\b"),
                0x0c => self.str("\\f"),
                _ => {
                    self.str("\\u00");
                    self.byte(b"0123456789abcdef"[(b >> 4) as usize]);
                    self.byte(b"0123456789abcdef"[(b & 15) as usize]);
                }
            }
        }
        self.buf.extend_from_slice(&bytes[run..]);
        self.byte(b'"');
    }

    /// Quotes raw string or template text, decoding its escapes first.
    fn quoted_raw(&mut self, raw: &str) {
        if raw.contains('\\') {
            self.quoted(&unescape(raw));
        } else {
            self.quoted(raw);
        }
    }

    fn span(&mut self, span: Span) {
        self.str("\"line\":");
        self.u32(span.line);
        self.str(",\"col\":");
        self.u32(span.col);
        self.str(",\"end_col\":");
        self.u32(span.end_col);
    }

    /// Streams out what is buffered, once there is enough of it.
    fn spill(&mut self) {
        if self.buf.len() >= FLUSH_AT {
            self.flush();
        }
    }

    fn flush(&mut self) {
        if let Some(sink) = self.sink.as_mut() {
            if self.result.is_ok() {
                self.result = sink.write_all(&self.buf);
            }
            self.buf.clear();
        }
    }

    fn ty(&mut self, ty: &Type) {
        match ty {
            Type::Named(name) => self.quoted(name),
            Type::Option(inner) => {
                self.str("{\"option\":");
                self.ty(inner);
                self.byte(b'}');
            }
            Type::List(inner) => {
                self.str("{\"list\":");
                self.ty(inner);
                self.byte(b'}');
            }
            Type::Enum(cases) => {
                self.str("{\"enum\":[");
                for (i, case) in cases.iter().enumerate() {
                    if i > 0 {
                        self.byte(b',');
                    }
                    self.quoted(case);
                }
                self.str("]}");
            }
        }
    }

    fn exprs(&mut self, d: &FnDecl, items: Run) {
        self.byte(b'[');
        for (i, &item) in d.kids(items).iter().enumerate() {
            if i > 0 {
                self.byte(b',');
            }
            self.expr(d, item);
        }
        self.byte(b']');
    }

    fn expr(&mut self, d: &FnDecl, id: Id) {
        let e = d.node(id);
        self.str("{\"k\":");
        match e.kind {
            ExprKind::Number(raw) => {
                self.str("\"number\",\"v\":");
                self.number(d.text(raw));
            }
            ExprKind::Str(raw) => {
                self.str("\"str\",\"v\":");
                self.quoted_raw(d.text(raw));
            }
            ExprKind::Bool(b) => self.str(if b {
                "\"bool\",\"v\":true"
            } else {
                "\"bool\",\"v\":false"
            }),
            ExprKind::None => self.str("\"none\""),
            ExprKind::Some(inner) => {
                self.str("\"some\",\"e\":");
                self.expr(d, inner);
            }
            ExprKind::List(items) => {
                self.str("\"list\",\"items\":");
                self.exprs(d, items);
            }
            ExprKind::Ident(name) => {
                self.str("\"ident\",\"name\":");
                self.quoted(d.text(name));
            }
            ExprKind::Member { obj, field } => {
                self.str("\"member\",\"obj\":");
                self.expr(d, obj);
                self.str(",\"field\":");
                self.quoted(d.text(field));
            }
            ExprKind::Call { name, args } => {
                self.str("\"call\",\"name\":");
                self.quoted(d.text(name));
                self.str(",\"args\":");
                self.exprs(d, args);
            }
            ExprKind::Named { name, e } => {
                self.str("\"named\",\"name\":");
                self.quoted(d.text(name));
                self.str(",\"e\":");
                self.expr(d, e);
            }
            ExprKind::Unary { op, e } => {
                self.str("\"unary\",\"op\":\"");
                self.str(OPS[op as usize]);
                self.str("\",\"e\":");
                self.expr(d, e);
            }
            ExprKind::Binary { op, l, r } => {
                self.str("\"binary\",\"op\":\"");
                self.str(OPS[op as usize]);
                self.str("\",\"l\":");
                self.expr(d, l);
                self.str(",\"r\":");
                self.expr(d, r);
            }
            ExprKind::Ternary { c, a, b } => {
                self.str("\"ternary\",\"c\":");
                self.expr(d, c);
                self.str(",\"a\":");
                self.expr(d, a);
                self.str(",\"b\":");
                self.expr(d, b);
            }
            ExprKind::Match {
                subject,
                var,
                some,
                none,
            } => {
                self.str("\"match\",\"subject\":");
                self.expr(d, subject);
                self.str(",\"var\":");
                self.quoted(d.text(var));
                self.str(",\"some\":");
                self.expr(d, some);
                self.str(",\"none\":");
                self.expr(d, none);
            }
            ExprKind::Arrow { params, body } => {
                self.str("\"arrow\",\"params\":[");
                for (i, &p) in d.names(params).iter().enumerate() {
                    if i > 0 {
                        self.byte(b',');
                    }
                    self.quoted(d.text(p));
                }
                self.str("],\"body\":");
                self.expr(d, body);
            }
            ExprKind::Template(parts) => {
                self.str("\"template\",\"parts\":[");
                for (i, &part) in d.kids(parts).iter().enumerate() {
                    if i > 0 {
                        self.byte(b',');
                    }
                    match d.node(part).kind {
                        ExprKind::TemplateText(raw) => {
                            self.str("{\"text\":");
                            self.quoted_raw(d.text(raw));
                        }
                        _ => {
                            self.str("{\"expr\":");
                            self.expr(d, part);
                        }
                    }
                    self.byte(b'}');
                }
                self.byte(b']');
            }
            ExprKind::TemplateText(_) => unreachable!("template text is written by its template"),
        }
        self.byte(b',');
        self.span(e.span);
        self.byte(b'}');
        self.spill();
    }

    /// The golden JSON line for `src`: the declaration, or its refusals joined by `\n`.
    fn dump(&mut self, src: &str) {
        match parse_fn(src) {
            Ok(decl) => {
                self.str("{\"fn\":");
                self.quoted(&decl.name);
                self.str(",\"params\":[");
                for (i, p) in decl.params.iter().enumerate() {
                    if i > 0 {
                        self.byte(b',');
                    }
                    self.str("{\"name\":");
                    self.quoted(&p.name);
                    self.str(",\"type\":");
                    self.ty(&p.ty);
                    self.byte(b',');
                    self.span(p.span);
                    self.byte(b'}');
                }
                self.str("],\"ret\":");
                self.ty(&decl.ret);
                self.str(",\"body\":");
                self.expr(&decl, decl.body);
                self.str(",\"resolve\":[");
                let mut first = true;
                each_ref(&decl, |name, span, to| {
                    if !first {
                        self.byte(b',');
                    }
                    first = false;
                    self.str("{\"name\":");
                    self.quoted(name);
                    self.byte(b',');
                    self.span(span);
                    self.str(",\"to\":");
                    match to {
                        Some(span) => {
                            self.byte(b'{');
                            self.span(span);
                            self.byte(b'}');
                        }
                        None => self.str("\"free\""),
                    }
                    self.byte(b'}');
                    self.spill();
                });
                self.str("]}");
            }
            Err(errors) => {
                for (i, e) in errors.iter().enumerate() {
                    if i > 0 {
                        self.byte(b'\n');
                    }
                    self.str("{\"error\":");
                    self.quoted(&e.id);
                    self.str(",\"message\":");
                    self.quoted(&e.message);
                    self.str(",\"line\":");
                    self.u32(e.line);
                    self.str(",\"col\":");
                    self.u32(e.col);
                    self.byte(b'}');
                }
            }
        }
    }
}

/// The golden JSON line for `src`: the declaration, or its refusals joined by `\n`.
pub fn dump(src: &str) -> String {
    let mut out = Out {
        // The JSON runs to several times the source's length.
        buf: Vec::with_capacity(src.len() * 16),
        sink: None,
        result: Ok(()),
    };
    out.dump(src);
    String::from_utf8(out.buf).expect("the dump is UTF-8")
}

/// Writes `dump(src)` to `sink` as it is built, without holding all of it.
pub fn dump_to(src: &str, sink: &mut dyn Write) -> io::Result<()> {
    let mut out = Out {
        buf: Vec::with_capacity(FLUSH_AT + FLUSH_AT / 4),
        sink: Some(sink),
        result: Ok(()),
    };
    out.dump(src);
    out.flush();
    out.result
}
