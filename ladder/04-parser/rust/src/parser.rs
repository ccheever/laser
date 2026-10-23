//! A parser for one `fn` declaration and its expression language, plus name
//! resolution and the JSON dump the goldens compare against.

use crate::{template_close, tokenize_all, LexError, Token, TokenKind, ESCAPES};
use std::fmt::Write as _;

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

impl From<&Token> for Span {
    fn from(token: &Token) -> Span {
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
pub struct FnDecl {
    pub name: String,
    pub params: Vec<Param>,
    pub ret: Type,
    pub body: Expr,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TemplatePart {
    Text(String),
    Expr(Expr),
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    Number(f64),
    Str(String),
    Bool(bool),
    None,
    Some(Box<Expr>),
    List(Vec<Expr>),
    Ident(String),
    Member {
        obj: Box<Expr>,
        field: String,
    },
    Call {
        name: String,
        args: Vec<Expr>,
    },
    Named {
        name: String,
        e: Box<Expr>,
    },
    Unary {
        op: &'static str,
        e: Box<Expr>,
    },
    Binary {
        op: &'static str,
        l: Box<Expr>,
        r: Box<Expr>,
    },
    Ternary {
        c: Box<Expr>,
        a: Box<Expr>,
        b: Box<Expr>,
    },
    Match {
        subject: Box<Expr>,
        var: String,
        some: Box<Expr>,
        none: Box<Expr>,
    },
    Arrow {
        params: Vec<String>,
        body: Box<Expr>,
    },
    Template(Vec<TemplatePart>),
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

fn keyword_as_value(word: &str, at: impl Into<Span>) -> SyntaxError {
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

fn describe(token: &Token) -> String {
    match &token.kind {
        TokenKind::Ident(s) | TokenKind::Punct(s) => format!("`{s}`"),
        TokenKind::Number(n) => format!("`{n}`"),
        TokenKind::Str(s) => format!("`\"{s}\"`"),
        TokenKind::Template(_) => "a template".into(),
        TokenKind::Newline => "the end of the line".into(),
        TokenKind::Indent | TokenKind::Dedent => "an indented line".into(),
        TokenKind::Eof => "the end of the file".into(),
    }
}

fn punct_is(token: &Token, p: &str) -> bool {
    matches!(&token.kind, TokenKind::Punct(s) if s == p)
}

fn ident_is(token: &Token, word: &str) -> bool {
    matches!(&token.kind, TokenKind::Ident(s) if s == word)
}

fn binary_op(token: &Token) -> Option<(&'static str, u8)> {
    let text = match &token.kind {
        TokenKind::Punct(s) | TokenKind::Ident(s) => s.as_str(),
        _ => return None,
    };
    Some(match text {
        "||" | "or" => ("||", 1),
        "&&" | "and" => ("&&", 2),
        "==" => ("==", 3),
        "!=" => ("!=", 3),
        "<" => ("<", 4),
        "<=" => ("<=", 4),
        ">" => (">", 4),
        ">=" => (">=", 4),
        "+" => ("+", 5),
        "-" => ("-", 5),
        "*" => ("*", 6),
        "/" => ("/", 6),
        "%" => ("%", 6),
        _ => return None,
    })
}

type PResult<T> = Result<T, SyntaxError>;

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    depth: usize,
}

impl Parser {
    fn peek(&self) -> &Token {
        self.peek_at(0)
    }

    fn peek_at(&self, offset: usize) -> &Token {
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
            format!("expected {what}, found {}", describe(token)),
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
        if ident_is(self.peek(), word) {
            Ok(self.advance())
        } else {
            Err(self.expected(&format!("`{word}`")))
        }
    }

    /// An identifier that is not a reserved word, as a binder or a name.
    fn expect_name(&mut self, what: &str) -> PResult<(String, Span)> {
        let token = self.peek();
        match &token.kind {
            TokenKind::Ident(s) if is_reserved(s) => Err(keyword_as_value(s, token)),
            TokenKind::Ident(s) => {
                let name = s.clone();
                Ok((name, self.advance()))
            }
            _ => Err(self.expected(what)),
        }
    }

    /// The `(` that begins a call must follow its name (at `offset`) on the same line.
    fn call_paren_follows(&self, offset: usize) -> bool {
        let name = self.peek_at(offset);
        let next = self.peek_at(offset + 1);
        punct_is(next, "(") && next.line == name.line
    }

    fn deeper(&mut self) -> PResult<()> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(refusal(
                "syntax-expression-depth",
                format!("this expression is more than {MAX_DEPTH} operations deep; give its parts names and combine those"),
                self.peek(),
            ));
        }
        Ok(())
    }

    fn parse_decl(&mut self) -> PResult<FnDecl> {
        self.expect_word("fn")?;
        let (name, _) = self.expect_name("the function's name")?;
        self.expect_punct("(")?;
        let mut params: Vec<Param> = Vec::new();
        while !punct_is(self.peek(), ")") {
            let (pname, span) = self.expect_name("a parameter name")?;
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
        if !matches!(self.peek().kind, TokenKind::Newline | TokenKind::Eof) {
            return Err(self.expected("the end of the line after the function's body"));
        }
        self.advance();
        while matches!(self.peek().kind, TokenKind::Dedent) {
            self.advance();
        }
        if !matches!(self.peek().kind, TokenKind::Eof) {
            return Err(self.expected("the end of the declaration"));
        }
        Ok(FnDecl {
            name,
            params,
            ret,
            body,
        })
    }

    fn parse_type(&mut self) -> PResult<Type> {
        let TokenKind::Ident(name) = &self.peek().kind else {
            return Err(self.expected("a type"));
        };
        let name = name.clone();
        let span = self.advance();
        let mut ty = match name.as_str() {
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
                    match &self.peek().kind {
                        TokenKind::Str(s) => {
                            cases.push(s.clone());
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
            _ => Type::Named(name),
        };
        while punct_is(self.peek(), "[") && punct_is(self.peek_at(1), "]") {
            self.pos += 2;
            ty = Type::List(Box::new(ty));
        }
        Ok(ty)
    }

    fn parse_expr(&mut self) -> PResult<Expr> {
        self.deeper()?;
        let c = self.parse_binary(1)?;
        let result = if punct_is(self.peek(), "?") {
            self.advance();
            let next = self.peek();
            if punct_is(next, "?") || punct_is(next, ".") {
                let idiom = if punct_is(next, "?") { "??" } else { "?." };
                return Err(refusal(
                    "syntax-refused-idiom",
                    format!("Contract has no `{idiom}`: {OPTION_HINT}"),
                    next,
                ));
            }
            let a = self.parse_expr()?;
            if !punct_is(self.peek(), ":") {
                let after = self.tokens[self.pos..]
                    .iter()
                    .skip(1)
                    .find(|t| !matches!(t.kind, TokenKind::Indent | TokenKind::Dedent));
                if matches!(self.peek().kind, TokenKind::Newline)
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
            let span = c.span;
            Expr {
                kind: ExprKind::Ternary {
                    c: Box::new(c),
                    a: Box::new(a),
                    b: Box::new(b),
                },
                span,
            }
        } else {
            c
        };
        self.depth -= 1;
        Ok(result)
    }

    fn parse_binary(&mut self, min: u8) -> PResult<Expr> {
        let saved = self.depth;
        let mut left = self.parse_unary()?;
        while let Some((op, prec)) = binary_op(self.peek()) {
            if prec < min {
                break;
            }
            self.advance();
            if (op == "==" || op == "!=") && punct_is(self.peek(), "=") {
                let (bad, good) = if op == "==" {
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
            // Each operator in a left-associative chain nests the tree one level deeper.
            self.deeper()?;
            let right = self.parse_binary(prec + 1)?;
            let span = left.span;
            left = Expr {
                kind: ExprKind::Binary {
                    op,
                    l: Box::new(left),
                    r: Box::new(right),
                },
                span,
            };
        }
        self.depth = saved;
        Ok(left)
    }

    fn parse_unary(&mut self) -> PResult<Expr> {
        let token = self.peek();
        let op = if punct_is(token, "-") {
            "-"
        } else if punct_is(token, "!") || ident_is(token, "not") {
            "!"
        } else {
            return self.parse_postfix();
        };
        let span = self.advance();
        self.deeper()?;
        let e = self.parse_unary()?;
        self.depth -= 1;
        Ok(Expr {
            kind: ExprKind::Unary { op, e: Box::new(e) },
            span,
        })
    }

    fn parse_postfix(&mut self) -> PResult<Expr> {
        let mut e = self.parse_primary()?;
        loop {
            let token = self.peek();
            if punct_is(token, ".") {
                let TokenKind::Ident(field) = &self.peek_at(1).kind else {
                    self.advance();
                    return Err(self.expected("a field name after `.`"));
                };
                let field = field.clone();
                let calls = self.call_paren_follows(1);
                self.advance();
                let name = self.advance();
                let kind = if field == "length" {
                    ExprKind::Call {
                        name: field,
                        args: vec![e],
                    }
                } else if calls {
                    if !METHODS.contains(&field.as_str()) {
                        return Err(refusal(
                            "syntax-method-call",
                            format!("`.{field}(…)` is a method call: `.` reads a record's field, and `{field}` is not one of the methods Contract has (`contract vocab {field}` says what is)"),
                            name,
                        ));
                    }
                    let mut args = vec![e];
                    args.extend(self.parse_args()?);
                    ExprKind::Call { name: field, args }
                } else {
                    ExprKind::Member {
                        obj: Box::new(e),
                        field,
                    }
                };
                e = Expr { kind, span: name };
            } else if punct_is(token, "[") {
                let prev = &self.tokens[self.pos - 1];
                if token.line == prev.line && token.col == prev.end_col {
                    return Err(refusal("syntax-refused-idiom", "Contract has no `xs[i]`: write `xs.at(i)`, an option (`none` past the end; a negative index counts from the end, unlike `xs[i]`); for text, `s.slice(i, i + 1)`", token));
                }
                break;
            } else {
                break;
            }
        }
        Ok(e)
    }

    /// Arguments after a call's name: `(` already next, through the closing `)`.
    fn parse_args(&mut self) -> PResult<Vec<Expr>> {
        self.advance();
        let mut args = Vec::new();
        while !punct_is(self.peek(), ")") {
            let token = self.peek();
            let arg = match &token.kind {
                TokenKind::Ident(name) if punct_is(self.peek_at(1), "=") && !is_reserved(name) => {
                    let name = name.clone();
                    let span = self.advance();
                    self.advance();
                    let e = self.parse_expr()?;
                    Expr {
                        kind: ExprKind::Named {
                            name,
                            e: Box::new(e),
                        },
                        span,
                    }
                }
                _ => self.parse_expr()?,
            };
            args.push(arg);
            if punct_is(self.peek(), ",") {
                self.advance();
            } else if !punct_is(self.peek(), ")") {
                return Err(self.expected("`,` or `)` in the arguments"));
            }
        }
        self.advance();
        Ok(args)
    }

    /// The parameter names of an arrow starting here, if a `=>` follows them.
    fn arrow_params(&self) -> Option<(Vec<String>, usize)> {
        let ident = |t: &Token| match &t.kind {
            TokenKind::Ident(s) if !is_reserved(s) => Some(s.clone()),
            _ => None,
        };
        let first = self.peek();
        if let Some(name) = ident(first) {
            return punct_is(self.peek_at(1), "=>").then(|| (vec![name], 2));
        }
        if !punct_is(first, "(") {
            return None;
        }
        let mut params = Vec::new();
        let mut offset = 1;
        if !punct_is(self.peek_at(offset), ")") {
            loop {
                params.push(ident(self.peek_at(offset))?);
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
        punct_is(self.peek_at(offset), "=>").then_some((params, offset + 1))
    }

    fn parse_arrow(&mut self, params: Vec<String>, skip: usize) -> PResult<Expr> {
        let span = Span::from(self.peek());
        self.pos += skip;
        let body = self.parse_expr()?;
        if let ExprKind::Ident(name) = &body.kind {
            let next = self.peek();
            if !punct_is(next, ",") && !punct_is(next, ")") {
                return Err(SyntaxError {
                    id: "syntax-callback-view".into(),
                    message: format!("a callback's body is the bare name `{name}` followed by {}: a callback returns a value, so pass the function by name or write the call it makes", describe(next)),
                    line: body.span.line,
                    col: body.span.col,
                });
            }
        }
        Ok(Expr {
            kind: ExprKind::Arrow {
                params,
                body: Box::new(body),
            },
            span,
        })
    }

    fn parse_primary(&mut self) -> PResult<Expr> {
        if let Some((params, skip)) = self.arrow_params() {
            return self.parse_arrow(params, skip);
        }
        let token = self.peek();
        let span = Span::from(token);
        let kind = match &token.kind {
            TokenKind::Number(n) => ExprKind::Number(*n),
            TokenKind::Str(s) => ExprKind::Str(s.clone()),
            TokenKind::Template(raw) => {
                let raw = raw.clone();
                let parts = self.parse_template(&raw, span)?;
                self.advance();
                return Ok(Expr {
                    kind: ExprKind::Template(parts),
                    span,
                });
            }
            TokenKind::Punct(p) => match p.as_str() {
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
            TokenKind::Ident(word) => {
                let calls = self.call_paren_follows(0);
                match word.as_str() {
                    "some" if calls => return self.parse_some(),
                    "true" | "false" | "none" | "some" if calls || word == "some" => {
                        return Err(keyword_as_value(word, span))
                    }
                    "true" => ExprKind::Bool(true),
                    "false" => ExprKind::Bool(false),
                    "none" => ExprKind::None,
                    "match" => return self.parse_match(),
                    w if is_reserved(w) => return Err(keyword_as_value(w, span)),
                    _ if calls => {
                        let name = word.clone();
                        return self.parse_call(name, span);
                    }
                    _ => ExprKind::Ident(word.clone()),
                }
            }
            _ => return Err(self.expected_expression()),
        };
        self.advance();
        Ok(Expr { kind, span })
    }

    fn expected_expression(&self) -> SyntaxError {
        let token = self.peek();
        refusal(
            "syntax-expected-expression",
            format!("expected an expression, found {}", describe(token)),
            token,
        )
    }

    /// A call `name(args)`, with the name (at `span`) current and `(` next.
    fn parse_call(&mut self, name: String, span: Span) -> PResult<Expr> {
        self.advance();
        let args = self.parse_args()?;
        let is_method = name == "length" || METHODS.contains(&name.as_str());
        if is_method && !args.is_empty() {
            let receiver = match &args[0].kind {
                ExprKind::Ident(r) => r.as_str(),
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
        Ok(Expr {
            kind: ExprKind::Call { name, args },
            span,
        })
    }

    fn parse_some(&mut self) -> PResult<Expr> {
        let span = self.advance();
        self.advance();
        let e = self.parse_expr()?;
        if punct_is(self.peek(), ",") {
            return Err(refusal("syntax-refused-idiom", "`some(x)` makes an option; `some` is refused (LLP 1017.003: lists have `map`, `filter`, `join`, `concat`, `slice`, `includes` and `indexOf`): write `xs.map(x => …).includes(true)`, or compute it in the data source and hand the view the result", self.peek()));
        }
        self.expect_punct(")")?;
        Ok(Expr {
            kind: ExprKind::Some(Box::new(e)),
            span,
        })
    }

    fn parse_list(&mut self) -> PResult<Expr> {
        let span = self.advance();
        let mut items = Vec::new();
        while !punct_is(self.peek(), "]") {
            items.push(self.parse_expr()?);
            if punct_is(self.peek(), ",") {
                self.advance();
            } else if !punct_is(self.peek(), "]") {
                return Err(self.expected("`,` or `]` in the list"));
            }
        }
        self.advance();
        Ok(Expr {
            kind: ExprKind::List(items),
            span,
        })
    }

    fn parse_match(&mut self) -> PResult<Expr> {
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
        Ok(Expr {
            kind: ExprKind::Match {
                subject: Box::new(subject),
                var,
                some: Box::new(some),
                none: Box::new(none),
            },
            span,
        })
    }

    /// Splits a template's raw text into decoded text and parsed `${…}` holes.
    fn parse_template(&mut self, raw: &str, span: Span) -> PResult<Vec<TemplatePart>> {
        let bytes = raw.as_bytes();
        // Column of raw[0]: just past the opening backtick.
        let base = span.col + 1;
        let at = |offset: usize| Span {
            col: base + offset as u32,
            ..span
        };
        let mut parts = Vec::new();
        let mut text = String::new();
        let mut segment = 0;
        let mut pos = 0;
        while pos < bytes.len() {
            match bytes[pos] {
                b'\\' => {
                    text.push_str(&raw[segment..pos]);
                    let escaped = raw[pos + 1..].chars().next().unwrap_or('\\');
                    text.push(match escaped {
                        'n' => '\n',
                        't' => '\t',
                        '"' | '\\' | '`' | '$' => escaped,
                        _ => {
                            return Err(refusal(
                                "syntax-bad-escape",
                                format!("unknown escape `\\{escaped}`; {ESCAPES}"),
                                at(pos),
                            ))
                        }
                    });
                    pos += 1 + escaped.len_utf8();
                    segment = pos;
                }
                b'$' if bytes.get(pos + 1) == Some(&b'{') => {
                    text.push_str(&raw[segment..pos]);
                    if !text.is_empty() {
                        parts.push(TemplatePart::Text(std::mem::take(&mut text)));
                    }
                    let start = pos + 2;
                    let Some(end) = template_close(bytes, start, vec![Some(1)]) else {
                        return Err(refusal(
                            "syntax-unterminated-template-expr",
                            "the template's `${` never closes with `}`",
                            at(pos),
                        ));
                    };
                    let expr = self.parse_hole(&raw[start..end], span.line, base + start as u32)?;
                    parts.push(TemplatePart::Expr(expr));
                    pos = end + 1;
                    segment = pos;
                }
                _ => pos += 1,
            }
        }
        text.push_str(&raw[segment..]);
        if !text.is_empty() {
            parts.push(TemplatePart::Text(text));
        }
        Ok(parts)
    }

    /// Lexes and parses a template hole on its own, shifted to `line:col`.
    fn parse_hole(&mut self, src: &str, line: u32, col: u32) -> PResult<Expr> {
        let shift = col - 1;
        let tokens = tokenize_all(src).map_err(|errors| {
            let mut e = SyntaxError::from(errors.into_iter().next().expect("a refusal"));
            e.line = line;
            e.col += shift;
            e
        })?;
        let tokens = tokens
            .into_iter()
            .filter(|t| !matches!(t.kind, TokenKind::Indent | TokenKind::Dedent))
            .map(|t| Token {
                line,
                col: t.col + shift,
                end_col: t.end_col + shift,
                ..t
            })
            .collect();
        let mut hole = Parser {
            tokens,
            pos: 0,
            depth: self.depth,
        };
        let e = hole.parse_expr()?;
        let next = hole.peek();
        if !matches!(next.kind, TokenKind::Newline | TokenKind::Eof) {
            return Err(refusal(
                "syntax-template-expr",
                format!(
                    "a template's `${{…}}` holds one expression, but {} follows it",
                    describe(next)
                ),
                next,
            ));
        }
        Ok(e)
    }
}

pub fn parse_fn(src: &str) -> Result<FnDecl, Vec<SyntaxError>> {
    let tokens = tokenize_all(src).map_err(|errors| {
        errors
            .into_iter()
            .map(SyntaxError::from)
            .collect::<Vec<_>>()
    })?;
    let mut parser = Parser {
        tokens,
        pos: 0,
        depth: 0,
    };
    parser.parse_decl().map_err(|e| vec![e])
}

/// Every identifier reference in `decl`'s body, in printing order.
pub fn resolve(decl: &FnDecl) -> Vec<Ref> {
    let mut scope: Vec<(&str, Span)> = decl
        .params
        .iter()
        .map(|p| (p.name.as_str(), p.span))
        .collect();
    let mut refs = Vec::new();
    resolve_expr(&decl.body, &mut scope, &mut refs);
    refs
}

fn resolve_expr<'a>(e: &'a Expr, scope: &mut Vec<(&'a str, Span)>, refs: &mut Vec<Ref>) {
    match &e.kind {
        ExprKind::Number(_) | ExprKind::Str(_) | ExprKind::Bool(_) | ExprKind::None => {}
        ExprKind::Ident(name) => refs.push(Ref {
            name: name.clone(),
            span: e.span,
            to: scope.iter().rev().find(|(n, _)| n == name).map(|(_, s)| *s),
        }),
        ExprKind::Some(inner)
        | ExprKind::Member { obj: inner, .. }
        | ExprKind::Named { e: inner, .. }
        | ExprKind::Unary { e: inner, .. } => resolve_expr(inner, scope, refs),
        ExprKind::List(items) | ExprKind::Call { args: items, .. } => {
            for item in items {
                resolve_expr(item, scope, refs);
            }
        }
        ExprKind::Binary { l, r, .. } => {
            resolve_expr(l, scope, refs);
            resolve_expr(r, scope, refs);
        }
        ExprKind::Ternary { c, a, b } => {
            resolve_expr(c, scope, refs);
            resolve_expr(a, scope, refs);
            resolve_expr(b, scope, refs);
        }
        ExprKind::Match {
            subject,
            var,
            some,
            none,
        } => {
            resolve_expr(subject, scope, refs);
            scope.push((var, e.span));
            resolve_expr(some, scope, refs);
            scope.pop();
            resolve_expr(none, scope, refs);
        }
        ExprKind::Arrow { params, body } => {
            let outer = scope.len();
            scope.extend(params.iter().map(|p| (p.as_str(), e.span)));
            resolve_expr(body, scope, refs);
            scope.truncate(outer);
        }
        ExprKind::Template(parts) => {
            for part in parts {
                if let TemplatePart::Expr(expr) = part {
                    resolve_expr(expr, scope, refs);
                }
            }
        }
    }
}

pub(crate) fn quoted(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if c < ' ' => {
                write!(out, "\\u{:04x}", c as u32).unwrap();
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn write_span(out: &mut String, span: Span) {
    write!(
        out,
        "\"line\":{},\"col\":{},\"end_col\":{}",
        span.line, span.col, span.end_col
    )
    .unwrap();
}

fn write_type(out: &mut String, ty: &Type) {
    match ty {
        Type::Named(name) => quoted(out, name),
        Type::Option(inner) => {
            out.push_str("{\"option\":");
            write_type(out, inner);
            out.push('}');
        }
        Type::List(inner) => {
            out.push_str("{\"list\":");
            write_type(out, inner);
            out.push('}');
        }
        Type::Enum(cases) => {
            out.push_str("{\"enum\":[");
            for (i, case) in cases.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                quoted(out, case);
            }
            out.push_str("]}");
        }
    }
}

fn write_exprs(out: &mut String, items: &[Expr]) {
    out.push('[');
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        write_expr(out, item);
    }
    out.push(']');
}

fn write_expr(out: &mut String, e: &Expr) {
    out.push_str("{\"k\":");
    match &e.kind {
        ExprKind::Number(n) => write!(out, "\"number\",\"v\":{n}").unwrap(),
        ExprKind::Str(s) => {
            out.push_str("\"str\",\"v\":");
            quoted(out, s);
        }
        ExprKind::Bool(b) => write!(out, "\"bool\",\"v\":{b}").unwrap(),
        ExprKind::None => out.push_str("\"none\""),
        ExprKind::Some(inner) => {
            out.push_str("\"some\",\"e\":");
            write_expr(out, inner);
        }
        ExprKind::List(items) => {
            out.push_str("\"list\",\"items\":");
            write_exprs(out, items);
        }
        ExprKind::Ident(name) => {
            out.push_str("\"ident\",\"name\":");
            quoted(out, name);
        }
        ExprKind::Member { obj, field } => {
            out.push_str("\"member\",\"obj\":");
            write_expr(out, obj);
            out.push_str(",\"field\":");
            quoted(out, field);
        }
        ExprKind::Call { name, args } => {
            out.push_str("\"call\",\"name\":");
            quoted(out, name);
            out.push_str(",\"args\":");
            write_exprs(out, args);
        }
        ExprKind::Named { name, e } => {
            out.push_str("\"named\",\"name\":");
            quoted(out, name);
            out.push_str(",\"e\":");
            write_expr(out, e);
        }
        ExprKind::Unary { op, e } => {
            write!(out, "\"unary\",\"op\":\"{op}\",\"e\":").unwrap();
            write_expr(out, e);
        }
        ExprKind::Binary { op, l, r } => {
            write!(out, "\"binary\",\"op\":\"{op}\",\"l\":").unwrap();
            write_expr(out, l);
            out.push_str(",\"r\":");
            write_expr(out, r);
        }
        ExprKind::Ternary { c, a, b } => {
            out.push_str("\"ternary\",\"c\":");
            write_expr(out, c);
            out.push_str(",\"a\":");
            write_expr(out, a);
            out.push_str(",\"b\":");
            write_expr(out, b);
        }
        ExprKind::Match {
            subject,
            var,
            some,
            none,
        } => {
            out.push_str("\"match\",\"subject\":");
            write_expr(out, subject);
            out.push_str(",\"var\":");
            quoted(out, var);
            out.push_str(",\"some\":");
            write_expr(out, some);
            out.push_str(",\"none\":");
            write_expr(out, none);
        }
        ExprKind::Arrow { params, body } => {
            out.push_str("\"arrow\",\"params\":[");
            for (i, p) in params.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                quoted(out, p);
            }
            out.push_str("],\"body\":");
            write_expr(out, body);
        }
        ExprKind::Template(parts) => {
            out.push_str("\"template\",\"parts\":[");
            for (i, part) in parts.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                match part {
                    TemplatePart::Text(text) => {
                        out.push_str("{\"text\":");
                        quoted(out, text);
                    }
                    TemplatePart::Expr(expr) => {
                        out.push_str("{\"expr\":");
                        write_expr(out, expr);
                    }
                }
                out.push('}');
            }
            out.push(']');
        }
    }
    out.push(',');
    write_span(out, e.span);
    out.push('}');
}

/// The golden JSON line for `src`: the declaration, or its refusals joined by `\n`.
pub fn dump(src: &str) -> String {
    // The JSON runs to several times the source's length.
    let mut out = String::with_capacity(src.len() * 16);
    match parse_fn(src) {
        Ok(decl) => {
            out.push_str("{\"fn\":");
            quoted(&mut out, &decl.name);
            out.push_str(",\"params\":[");
            for (i, p) in decl.params.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str("{\"name\":");
                quoted(&mut out, &p.name);
                out.push_str(",\"type\":");
                write_type(&mut out, &p.ty);
                out.push(',');
                write_span(&mut out, p.span);
                out.push('}');
            }
            out.push_str("],\"ret\":");
            write_type(&mut out, &decl.ret);
            out.push_str(",\"body\":");
            write_expr(&mut out, &decl.body);
            out.push_str(",\"resolve\":[");
            for (i, r) in resolve(&decl).iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str("{\"name\":");
                quoted(&mut out, &r.name);
                out.push(',');
                write_span(&mut out, r.span);
                out.push_str(",\"to\":");
                match r.to {
                    Some(span) => {
                        out.push('{');
                        write_span(&mut out, span);
                        out.push('}');
                    }
                    None => out.push_str("\"free\""),
                }
                out.push('}');
            }
            out.push_str("]}");
        }
        Err(errors) => {
            for (i, e) in errors.iter().enumerate() {
                if i > 0 {
                    out.push('\n');
                }
                out.push_str("{\"error\":");
                quoted(&mut out, &e.id);
                out.push_str(",\"message\":");
                quoted(&mut out, &e.message);
                write!(out, ",\"line\":{},\"col\":{}}}", e.line, e.col).unwrap();
            }
        }
    }
    out
}
