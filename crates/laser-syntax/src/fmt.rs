//! Zero-knob deterministic, comment-preserving, self-verifying canonical formatter for Laser v2 Beam (`laser fmt`).
//!
//! Guarantees (`LLP 0032.000` Step 17.2 D4):
//! 1. **Zero comment loss:** extracts every `TokenKind::Comment` from the lossless CST with exact
//!    byte spans and classifies each as leading/standalone vs. trailing on the previous line;
//!    flushes all comments via a monotonic cursor anchored to syntax boundaries & keyword tokens.
//! 2. **Literal fidelity:** preserves raw numeric spelling (`0x...`, `0b...`, `_` separators)
//!    from `src`, and emits `b'\0'` / `b'\xNN'` for non-printable `Expr::Byte` literals.
//! 3. **Runtime self-verification (fail-closed):** before returning `Ok(formatted)`, verifies that
//!    `parse(&formatted)` produces zero syntax errors, the exact trimmed comment multiset is
//!    preserved 1-for-1, and a second formatting pass is byte-identical (`fmt(fmt(src)) == fmt(src)`).
//!
//! @ref LLP 0011.000#2-locked-canonical-beam-grammar-ll1-lossless-cst — canonical formatting
//! @ref LLP 0032.000#1-summary — Step 17.2 self-verifying comment-preserving formatter

use std::fmt::Write as _;

use crate::ast::*;
use crate::lexer::{Span, Token, TokenKind};
use crate::parser::parse;

/// Format Beam source into canonical form. If the source contains syntax errors or fails the
/// self-verification gate (parse roundtrip, exact comment preservation, or idempotence), fails
/// closed with `Err` without corrupting source code.
pub fn format_source(src: &str) -> Result<String, Vec<SyntaxError>> {
    let first = format_once(src)?;
    // Runtime self-verification (`LLP 0032.000` D4): verify exact comment preservation, zero parse
    // errors, and strict idempotence (`fmt(fmt(src)) == fmt(src)`).
    let parsed_in = parse(src);
    let parsed_out = parse(&first);
    if !parsed_out.errors.is_empty() {
        return Err(parsed_out.errors);
    }
    let in_comments = extract_comment_texts(src, &parsed_in.cst.tokens);
    let out_comments = extract_comment_texts(&first, &parsed_out.cst.tokens);
    if in_comments != out_comments {
        return Err(vec![SyntaxError {
            code: "LSR0099",
            span: Span::new(0, 0),
            message: format!(
                "formatter internal self-check failed: comment multiset mismatch (in={}, out={})",
                in_comments.len(),
                out_comments.len()
            ),
            hint: Some("Refusing to emit formatted output that alters comments.".into()),
        }]);
    }
    let second = format_once(&first)?;
    if first != second {
        return Err(vec![SyntaxError {
            code: "LSR0099",
            span: Span::new(0, 0),
            message: "formatter internal self-check failed: output is not idempotent".into(),
            hint: Some("Refusing to emit non-idempotent formatted output.".into()),
        }]);
    }
    Ok(first)
}

fn format_once(src: &str) -> Result<String, Vec<SyntaxError>> {
    let parsed = parse(src);
    if !parsed.errors.is_empty() {
        return Err(parsed.errors);
    }
    let comments = collect_comments(src, &parsed.cst.tokens);
    let mut f = Formatter::new(src, &parsed.cst.tokens, comments);
    f.format_file(&parsed.ast);
    Ok(f.out)
}

fn extract_comment_texts<'a>(src: &'a str, tokens: &[Token]) -> Vec<&'a str> {
    tokens
        .iter()
        .filter(|t| t.kind == TokenKind::Comment)
        .map(|t| t.text(src).trim_end())
        .collect()
}

#[derive(Clone, Debug)]
struct CommentEntry<'a> {
    span: Span,
    text: &'a str,
    is_trailing: bool,
    blank_line_before: bool,
}

fn collect_comments<'a>(src: &'a str, tokens: &[Token]) -> Vec<CommentEntry<'a>> {
    let mut out = Vec::new();
    for (idx, tok) in tokens.iter().enumerate() {
        if tok.kind != TokenKind::Comment {
            continue;
        }
        // Trailing iff scanning backward hits a non-trivia token before a newline or SOF.
        let mut is_trailing = false;
        let mut newlines = 0usize;
        for prev in tokens[..idx].iter().rev() {
            match prev.kind {
                TokenKind::Whitespace => {}
                TokenKind::Newline => {
                    newlines += 1;
                }
                _ => {
                    if newlines == 0 {
                        is_trailing = true;
                    }
                    break;
                }
            }
        }
        out.push(CommentEntry {
            span: tok.span,
            text: tok.text(src).trim_end(),
            is_trailing,
            blank_line_before: !is_trailing && newlines >= 2,
        });
    }
    out
}

struct Formatter<'a> {
    src: &'a str,
    tokens: &'a [Token],
    comments: Vec<CommentEntry<'a>>,
    cursor: usize,
    out: String,
    indent: usize,
}

impl<'a> Formatter<'a> {
    fn new(src: &'a str, tokens: &'a [Token], comments: Vec<CommentEntry<'a>>) -> Self {
        Self {
            src,
            tokens,
            comments,
            cursor: 0,
            out: String::with_capacity(src.len() + 64),
            indent: 0,
        }
    }

    fn pad(&mut self) {
        for _ in 0..self.indent {
            self.out.push_str("  ");
        }
    }

    fn item_span(item: &Item) -> Span {
        match item {
            Item::Use(u) => u.span,
            Item::Record(r) => r.span,
            Item::Sum(s) => s.span,
            Item::TypeAlias(t) => t.span,
            Item::Extern(e) => e.span,
            Item::Const(c) => c.span,
            Item::Fn(f) => f.span,
            Item::Error(sp) => *sp,
        }
    }

    fn stmt_span(stmt: &Stmt) -> Span {
        match stmt {
            Stmt::Binding { span, .. }
            | Stmt::Assign { span, .. }
            | Stmt::Expr { span, .. }
            | Stmt::If { span, .. }
            | Stmt::For { span, .. }
            | Stmt::While { span, .. }
            | Stmt::With { span, .. }
            | Stmt::Match { span, .. }
            | Stmt::Return { span, .. }
            | Stmt::Give { span, .. }
            | Stmt::Fail { span, .. }
            | Stmt::Tailcall { span, .. }
            | Stmt::Break(span)
            | Stmt::Continue(span)
            | Stmt::Error(span) => *span,
        }
    }

    /// Find the start byte offset of a keyword/ident token immediately preceding `before_pos`
    /// (skipping trivia) matching `pred`. Falls back to `before_pos` if absent.
    fn find_prev_token_start(&self, before_pos: u32, pred: impl Fn(&Token) -> bool) -> u32 {
        let mut idx = self
            .tokens
            .partition_point(|t| t.span.start < before_pos);
        while idx > 0 {
            idx -= 1;
            let t = &self.tokens[idx];
            if t.kind.is_trivia() {
                continue;
            }
            if pred(t) {
                return t.span.start;
            }
            // Stop after checking at most a colon + keyword pair (`requires:` / `facets:` / `certify:` / `ensures:`)
            if t.kind != TokenKind::Colon {
                break;
            }
        }
        before_pos
    }

    /// Find the start byte offset of the first token matching `kind` inside `[lo, hi)`.
    fn find_token_in(&self, lo: u32, hi: u32, kind: TokenKind) -> Option<Span> {
        let start_idx = self.tokens.partition_point(|t| t.span.start < lo);
        for t in &self.tokens[start_idx..] {
            if t.span.start >= hi {
                break;
            }
            if t.kind == kind {
                return Some(t.span);
            }
        }
        None
    }

    /// True iff any unconsumed comment starts inside `[lo, hi)`.
    fn has_comment_in(&self, lo: u32, hi: u32) -> bool {
        self.comments[self.cursor..]
            .iter()
            .take_while(|c| c.span.start < hi)
            .any(|c| c.span.start >= lo)
    }

    /// Emit all unconsumed comments starting strictly before `byte_pos` as indented own-line comments.
    fn flush_comments_before(&mut self, byte_pos: u32, allow_leading_blank: bool) -> bool {
        let mut emitted_any = false;
        while self.cursor < self.comments.len() && self.comments[self.cursor].span.start < byte_pos
        {
            let blank_before = self.comments[self.cursor].blank_line_before;
            let text = self.comments[self.cursor].text;
            if blank_before
                && (emitted_any || allow_leading_blank)
                && !self.out.is_empty()
                && !self.out.ends_with("\n\n")
            {
                self.out.push('\n');
            }
            self.pad();
            self.out.push_str(text);
            self.out.push('\n');
            self.cursor += 1;
            emitted_any = true;
        }
        emitted_any
    }

    /// If the next unconsumed comment is a trailing comment on the SAME line immediately after
    /// `end_pos` (with no non-trivia token and no newline between `end_pos` and `comment.start`),
    /// emit `"  //..."` on the current line (caller emits `\n`).
    fn emit_trailing_comment(&mut self, end_pos: u32) {
        if self.cursor >= self.comments.len() {
            return;
        }
        let c = &self.comments[self.cursor];
        if !c.is_trailing || c.span.start < end_pos {
            return;
        }
        // Confirm no newline or non-trivia token lies between `end_pos` and `c.span.start`.
        let slice = &self.src[end_pos as usize..c.span.start as usize];
        if slice.contains('\n') {
            return;
        }
        let tok_idx = self.tokens.partition_point(|t| t.span.start < end_pos);
        for t in &self.tokens[tok_idx..] {
            if t.span.start >= c.span.start {
                break;
            }
            if !t.kind.is_trivia() && t.span.start >= end_pos {
                return;
            }
        }
        self.out.push_str("  ");
        self.out.push_str(c.text);
        self.cursor += 1;
    }

    fn format_file(&mut self, file: &FileAst) {
        for (i, item) in file.items.iter().enumerate() {
            let sp = Self::item_span(item);
            if i > 0 {
                let prev_use = matches!(file.items[i - 1], Item::Use(_));
                let cur_use = matches!(item, Item::Use(_));
                if !(prev_use && cur_use) && !self.out.ends_with("\n\n") {
                    self.out.push('\n');
                }
            }
            let had_comment = self.flush_comments_before(sp.start, i > 0);
            // If file started with header comments followed by a blank line before item 0, keep 1 blank line!
            if i == 0 && had_comment && self.has_blank_line_between_prev_comment_and(sp.start) {
                self.out.push('\n');
            }
            self.format_item(item);
        }
        // Flush any trailing comments at EOF.
        if self.cursor < self.comments.len() {
            self.flush_comments_before(u32::MAX, true);
        }
    }

    fn has_blank_line_between_prev_comment_and(&self, pos: u32) -> bool {
        if self.cursor == 0 {
            return false;
        }
        let prev_end = self.comments[self.cursor - 1].span.end as usize;
        let target = (pos as usize).min(self.src.len());
        if prev_end >= target {
            return false;
        }
        let nl = self.src[prev_end..target].bytes().filter(|&b| b == b'\n').count();
        nl >= 2
    }

    fn format_attrs(&mut self, attrs: &[Attr]) {
        if attrs.is_empty() {
            return;
        }
        for (i, a) in attrs.iter().enumerate() {
            if i > 0 {
                self.out.push(' ');
            }
            let _ = write!(self.out, "@{}", a.name);
            if let Some(arg) = &a.arg {
                let _ = write!(self.out, "({arg})");
            }
        }
        self.emit_trailing_comment(attrs.last().unwrap().span.end);
        self.out.push('\n');
    }

    fn format_item(&mut self, item: &Item) {
        match item {
            Item::Use(u) => {
                self.out.push_str("use ");
                self.out.push_str(&u.path.join("."));
                if !u.symbols.is_empty() {
                    let _ = write!(self.out, ".{{{}}}", u.symbols.join(", "));
                }
                self.emit_trailing_comment(u.span.end);
                self.out.push('\n');
            }
            Item::Const(c) => {
                self.format_attrs(&c.attrs);
                if c.is_pub {
                    self.out.push_str("pub ");
                }
                let _ = write!(self.out, "const {}: ", c.name);
                self.format_type(&c.ty);
                self.out.push_str(" = ");
                self.format_expr(&c.value);
                self.emit_trailing_comment(c.span.end);
                self.out.push('\n');
            }
            Item::Record(r) => {
                self.format_attrs(&r.attrs);
                if r.is_pub {
                    self.out.push_str("pub ");
                }
                let kw = match r.kind {
                    RecordKind::Record => "record",
                    RecordKind::Slab => "slab",
                    RecordKind::ReprC => "repr_c",
                };
                let _ = write!(self.out, "{kw} {}", r.name);
                self.format_generics(&r.type_params);
                self.out.push_str(" {");
                if let Some(lb) = self.find_token_in(r.span.start, r.span.end, TokenKind::LBrace) {
                    self.emit_trailing_comment(lb.end);
                }
                self.out.push('\n');
                self.indent += 1;
                for fld in &r.fields {
                    self.flush_comments_before(fld.span.start, true);
                    self.pad();
                    let _ = write!(self.out, "{}: ", fld.name);
                    self.format_type(&fld.ty);
                    self.emit_trailing_comment(fld.span.end);
                    self.out.push('\n');
                }
                self.flush_comments_before(r.span.end, true);
                self.indent -= 1;
                self.out.push('}');
                self.emit_trailing_comment(r.span.end);
                self.out.push('\n');
            }
            Item::Sum(s) => {
                self.format_attrs(&s.attrs);
                if s.is_pub {
                    self.out.push_str("pub ");
                }
                let _ = write!(self.out, "sum {}", s.name);
                self.format_generics(&s.type_params);
                self.out.push_str(" {");
                if let Some(lb) = self.find_token_in(s.span.start, s.span.end, TokenKind::LBrace) {
                    self.emit_trailing_comment(lb.end);
                }
                self.out.push('\n');
                self.indent += 1;
                for v in &s.variants {
                    self.flush_comments_before(v.span.start, true);
                    self.pad();
                    self.out.push_str(&v.name);
                    if !v.fields.is_empty() {
                        self.out.push('(');
                        for (i, fld) in v.fields.iter().enumerate() {
                            if i > 0 {
                                self.out.push_str(", ");
                            }
                            let _ = write!(self.out, "{}: ", fld.name);
                            self.format_type(&fld.ty);
                        }
                        self.out.push(')');
                    }
                    self.emit_trailing_comment(v.span.end);
                    self.out.push('\n');
                }
                self.flush_comments_before(s.span.end, true);
                self.indent -= 1;
                self.out.push('}');
                self.emit_trailing_comment(s.span.end);
                self.out.push('\n');
            }
            Item::TypeAlias(t) => {
                self.format_attrs(&t.attrs);
                if t.is_pub {
                    self.out.push_str("pub ");
                }
                let _ = write!(self.out, "type {} = ", t.name);
                if let Some(ty) = &t.target_ty {
                    self.format_type(ty);
                    self.emit_trailing_comment(t.span.end);
                    self.out.push('\n');
                } else {
                    self.out.push_str("fn");
                    self.format_params(&t.params, t.span);
                    if let Some(ret) = &t.ret_ty {
                        self.out.push_str(" -> ");
                        self.format_type(ret);
                    }
                    self.out.push('\n');
                    if !t.facets.is_empty() {
                        self.out.push_str("  facets: ");
                        self.format_facets(&t.facets);
                        self.out.push('\n');
                    }
                }
            }
            Item::Extern(e) => {
                self.format_attrs(&e.attrs);
                if e.is_pub {
                    self.out.push_str("pub ");
                }
                let _ = write!(self.out, "extern {}: ", e.name);
                self.format_type(&e.ty);
                self.emit_trailing_comment(e.span.end);
                self.out.push('\n');
            }
            Item::Fn(f) => {
                self.format_attrs(&f.attrs);
                // Flush any comments sitting between `@attr` and `pub fn` / `fn`.
                let fn_kw_start = if f.is_pub {
                    self.find_prev_token_start(f.header_span.start, |t| t.kind == TokenKind::KwPub)
                } else {
                    f.header_span.start
                };
                self.flush_comments_before(fn_kw_start, false);
                if f.is_pub {
                    self.out.push_str("pub ");
                }
                let _ = write!(self.out, "fn {}", f.name);
                self.format_generics(&f.generic_params);
                self.format_params(&f.params, f.header_span);
                if let Some(ret) = &f.ret_ty {
                    self.out.push_str(" -> ");
                    self.format_type(ret);
                }
                let has_clauses = !f.facets.is_empty()
                    || !f.certify.is_empty()
                    || !f.validated.is_empty()
                    || !f.requires.is_empty()
                    || !f.ensures.is_empty();
                let sig_end = f
                    .ret_ty
                    .as_ref()
                    .map(|r| r.span().end)
                    .or_else(|| {
                        self.find_token_in(f.header_span.start, f.body.span.start, TokenKind::RParen)
                            .map(|s| s.end)
                    })
                    .unwrap_or(f.header_span.end);
                let has_header_comment = self.has_comment_in(sig_end, f.body.span.start);
                if has_clauses || has_header_comment {
                    self.emit_trailing_comment(sig_end);
                    self.out.push('\n');
                    if !f.facets.is_empty() {
                        let f_anchor = self.find_prev_token_start(f.facets[0].span.start, |t| {
                            t.kind == TokenKind::Ident && t.text(self.src) == "facets"
                        });
                        self.indent += 1;
                        self.flush_comments_before(f_anchor, false);
                        self.indent -= 1;
                        self.out.push_str("  facets: ");
                        self.format_facets(&f.facets);
                        self.emit_trailing_comment(f.facets.last().unwrap().span.end);
                        self.out.push('\n');
                    }
                    if !f.certify.is_empty() {
                        if let Some(c_anchor) =
                            self.find_ident_in(f.header_span.start, f.body.span.start, "certify")
                        {
                            self.indent += 1;
                            self.flush_comments_before(c_anchor.start, false);
                            self.indent -= 1;
                        }
                        let _ = write!(self.out, "  certify: {}", f.certify.join(", "));
                        self.out.push('\n');
                    }
                    for condition in &f.validated {
                        let start = self.find_prev_token_start(condition.span().start, |t| {
                            t.kind == TokenKind::Ident && t.text(self.src) == "validated"
                        });
                        self.indent += 1;
                        self.flush_comments_before(start, false);
                        self.indent -= 1;
                        self.out.push_str("  validated: ");
                        self.format_expr(condition);
                        self.emit_trailing_comment(condition.span().end);
                        self.out.push('\n');
                    }
                    for req in &f.requires {
                        let r_anchor = self.find_prev_token_start(req.span().start, |t| {
                            t.kind == TokenKind::Ident && t.text(self.src) == "requires"
                        });
                        self.indent += 1;
                        self.flush_comments_before(r_anchor, false);
                        self.indent -= 1;
                        self.out.push_str("  requires: ");
                        self.format_expr(req);
                        self.emit_trailing_comment(req.span().end);
                        self.out.push('\n');
                    }
                    for ens in &f.ensures {
                        let e_anchor = self.find_prev_token_start(ens.span().start, |t| {
                            t.kind == TokenKind::Ident && t.text(self.src) == "ensures"
                        });
                        self.indent += 1;
                        self.flush_comments_before(e_anchor, false);
                        self.indent -= 1;
                        self.out.push_str("  ensures: ");
                        self.format_expr(ens);
                        self.emit_trailing_comment(ens.span().end);
                        self.out.push('\n');
                    }
                    self.flush_comments_before(f.body.span.start, false);
                } else {
                    self.out.push(' ');
                }
                self.format_block(&f.body);
                self.emit_trailing_comment(f.span.end);
                self.out.push('\n');
            }
            Item::Error(_) => {}
        }
    }

    fn find_ident_in(&self, lo: u32, hi: u32, text: &str) -> Option<Span> {
        let start_idx = self.tokens.partition_point(|t| t.span.start < lo);
        for t in &self.tokens[start_idx..] {
            if t.span.start >= hi {
                break;
            }
            if t.kind == TokenKind::Ident && t.text(self.src) == text {
                return Some(t.span);
            }
        }
        None
    }

    fn format_generics(&mut self, params: &[GenericParam]) {
        if params.is_empty() {
            return;
        }
        self.out.push('[');
        for (i, p) in params.iter().enumerate() {
            if i > 0 {
                self.out.push_str(", ");
            }
            self.out.push_str(&p.name);
            if let Some(ty) = &p.value_ty {
                self.out.push_str(": ");
                self.format_type(ty);
            }
        }
        self.out.push(']');
    }

    fn format_params(&mut self, params: &[Param], header_span: Span) {
        if params.is_empty() {
            self.out.push_str("()");
            return;
        }
        let lp = self.find_token_in(header_span.start, header_span.end, TokenKind::LParen);
        let rp = lp.and_then(|l| self.find_token_in(l.end, header_span.end, TokenKind::RParen));
        let has_inner_comment = lp
            .zip(rp)
            .is_some_and(|(l, r)| self.has_comment_in(l.end, r.start));
        if params.len() <= 2 && !has_inner_comment {
            self.out.push('(');
            for (i, p) in params.iter().enumerate() {
                if i > 0 {
                    self.out.push_str(", ");
                }
                self.format_param(p);
            }
            self.out.push(')');
            return;
        }
        self.out.push('(');
        if let Some(l) = lp {
            self.emit_trailing_comment(l.end);
        }
        self.out.push('\n');
        self.indent += 1;
        for p in params {
            self.flush_comments_before(p.span.start, false);
            self.pad();
            self.format_param(p);
            self.out.push(',');
            self.emit_trailing_comment(p.span.end);
            self.out.push('\n');
        }
        if let Some(r) = rp {
            self.flush_comments_before(r.start, false);
        }
        self.indent -= 1;
        self.pad();
        self.out.push(')');
    }

    fn format_param(&mut self, p: &Param) {
        if p.is_project {
            self.out.push_str("project ");
        }
        let m = match p.mode {
            ParamMode::In => "in",
            ParamMode::Out => "out",
            ParamMode::InOut => "inout",
            ParamMode::Move => "move",
        };
        let _ = write!(self.out, "{m} {}: ", p.name);
        self.format_type(&p.ty);
    }

    fn format_facets(&mut self, facets: &[FacetItem]) {
        for (i, fc) in facets.iter().enumerate() {
            if i > 0 {
                self.out.push_str(", ");
            }
            self.out.push_str(&fc.name);
            if let Some(arg) = &fc.arg {
                self.out.push('[');
                self.format_type(arg);
                self.out.push(']');
            }
        }
    }

    fn format_type(&mut self, ty: &TypeExpr) {
        match ty {
            TypeExpr::Named { name, args, .. } => {
                self.out.push_str(name);
                if !args.is_empty() {
                    self.out.push('[');
                    for (i, a) in args.iter().enumerate() {
                        if i > 0 {
                            self.out.push_str(", ");
                        }
                        self.format_type(a);
                    }
                    self.out.push(']');
                }
            }
            TypeExpr::Refined {
                base,
                binder,
                pred,
                ..
            } => {
                self.format_type(base);
                let _ = write!(self.out, "{{{binder}: ");
                self.format_expr(pred);
                self.out.push('}');
            }
            TypeExpr::IntLit { val, span } => {
                if let Some(raw) = self.raw_number(*span, TokenKind::IntLit) {
                    self.out.push_str(raw);
                } else {
                    let _ = write!(self.out, "{val}");
                }
            }
            TypeExpr::Error(_) => self.out.push('_'),
        }
    }

    fn format_block(&mut self, block: &Block) {
        self.out.push('{');
        if let Some(lb) = self.find_token_in(block.span.start, block.span.end, TokenKind::LBrace) {
            self.emit_trailing_comment(lb.end);
        }
        self.out.push('\n');
        self.indent += 1;
        for (i, stmt) in block.stmts.iter().enumerate() {
            let sp = Self::stmt_span(stmt);
            self.flush_comments_before(sp.start, i > 0);
            // Hoist any comments embedded inside single-line expressions (e.g. inside binary exprs)
            // cleanly before the statement so they are never lost or split across invalid newlines!
            if !self.stmt_handles_interior_comments(stmt) {
                self.flush_comments_before(sp.end, false);
            }
            self.pad();
            self.format_stmt(stmt);
            self.emit_trailing_comment(sp.end);
            self.out.push('\n');
        }
        self.flush_comments_before(block.span.end, !block.stmts.is_empty());
        self.indent -= 1;
        self.pad();
        self.out.push('}');
    }

    fn stmt_handles_interior_comments(&self, stmt: &Stmt) -> bool {
        matches!(
            stmt,
            Stmt::If { .. }
                | Stmt::For { .. }
                | Stmt::While { .. }
                | Stmt::With { .. }
                | Stmt::Match { .. }
        )
    }

    fn format_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Binding {
                is_mut,
                name,
                ty,
                value,
                ..
            } => {
                self.out.push_str(if *is_mut { "var " } else { "let " });
                self.out.push_str(name);
                if let Some(t) = ty {
                    self.out.push_str(": ");
                    self.format_type(t);
                }
                self.out.push_str(" = ");
                self.format_expr(value);
            }
            Stmt::Assign {
                target, op, value, ..
            } => {
                self.format_expr(target);
                let s = match op {
                    AssignOp::Eq => " = ",
                    AssignOp::PlusEq => " += ",
                    AssignOp::MinusEq => " -= ",
                    AssignOp::PlusPctEq => " +%= ",
                    AssignOp::MinusPctEq => " -%= ",
                };
                self.out.push_str(s);
                self.format_expr(value);
            }
            Stmt::Expr { expr, .. } => self.format_expr(expr),
            Stmt::If {
                cond,
                then_block,
                else_branch,
                ..
            } => {
                self.out.push_str("if ");
                self.format_expr(cond);
                self.out.push(' ');
                self.format_block(then_block);
                if let Some(eb) = else_branch {
                    self.out.push_str(" else ");
                    match eb {
                        ElseBranch::Block(b) => self.format_block(b),
                        ElseBranch::ElseIf(elif) => self.format_stmt(elif),
                    }
                }
            }
            Stmt::For {
                var,
                start,
                end,
                invariants,
                body,
                ..
            } => {
                let _ = write!(self.out, "for {var} in ");
                self.format_expr(start);
                self.out.push_str(" .. ");
                self.format_expr(end);
                self.out.push_str(" {");
                if let Some(lb) =
                    self.find_token_in(body.span.start, body.span.end, TokenKind::LBrace)
                {
                    self.emit_trailing_comment(lb.end);
                }
                self.out.push('\n');
                self.indent += 1;
                for inv in invariants {
                    let anchor = self.find_prev_token_start(inv.span().start, |t| {
                        t.kind == TokenKind::Ident && t.text(self.src) == "invariant"
                    });
                    self.flush_comments_before(anchor, true);
                    self.pad();
                    self.out.push_str("invariant ");
                    self.format_expr(inv);
                    self.emit_trailing_comment(inv.span().end);
                    self.out.push('\n');
                }
                for (i, s) in body.stmts.iter().enumerate() {
                    let sp = Self::stmt_span(s);
                    self.flush_comments_before(sp.start, i > 0 || !invariants.is_empty());
                    if !self.stmt_handles_interior_comments(s) {
                        self.flush_comments_before(sp.end, false);
                    }
                    self.pad();
                    self.format_stmt(s);
                    self.emit_trailing_comment(sp.end);
                    self.out.push('\n');
                }
                self.flush_comments_before(body.span.end, true);
                self.indent -= 1;
                self.pad();
                self.out.push('}');
            }
            Stmt::While {
                cond,
                invariants,
                decreases,
                body,
                ..
            } => {
                self.out.push_str("while ");
                self.format_expr(cond);
                self.out.push_str(" {");
                if let Some(lb) =
                    self.find_token_in(body.span.start, body.span.end, TokenKind::LBrace)
                {
                    self.emit_trailing_comment(lb.end);
                }
                self.out.push('\n');
                self.indent += 1;
                for inv in invariants {
                    let anchor = self.find_prev_token_start(inv.span().start, |t| {
                        t.kind == TokenKind::Ident && t.text(self.src) == "invariant"
                    });
                    self.flush_comments_before(anchor, true);
                    self.pad();
                    self.out.push_str("invariant ");
                    self.format_expr(inv);
                    self.emit_trailing_comment(inv.span().end);
                    self.out.push('\n');
                }
                if let Some(dec) = decreases {
                    let anchor = self.find_prev_token_start(dec.span().start, |t| {
                        t.kind == TokenKind::Ident && t.text(self.src) == "decreases"
                    });
                    self.flush_comments_before(anchor, true);
                    self.pad();
                    self.out.push_str("decreases ");
                    self.format_expr(dec);
                    self.emit_trailing_comment(dec.span().end);
                    self.out.push('\n');
                }
                for (i, s) in body.stmts.iter().enumerate() {
                    let sp = Self::stmt_span(s);
                    self.flush_comments_before(
                        sp.start,
                        i > 0 || !invariants.is_empty() || decreases.is_some(),
                    );
                    if !self.stmt_handles_interior_comments(s) {
                        self.flush_comments_before(sp.end, false);
                    }
                    self.pad();
                    self.format_stmt(s);
                    self.emit_trailing_comment(sp.end);
                    self.out.push('\n');
                }
                self.flush_comments_before(body.span.end, true);
                self.indent -= 1;
                self.pad();
                self.out.push('}');
            }
            Stmt::With {
                binding,
                expr,
                body,
                ..
            } => {
                let _ = write!(self.out, "with {binding} = ");
                self.format_expr(expr);
                self.out.push(' ');
                self.format_block(body);
            }
            Stmt::Match {
                scrutinee,
                arms,
                span,
            } => {
                self.out.push_str("match ");
                self.format_expr(scrutinee);
                self.out.push_str(" {");
                if let Some(lb) =
                    self.find_token_in(scrutinee.span().end, span.end, TokenKind::LBrace)
                {
                    self.emit_trailing_comment(lb.end);
                }
                self.out.push('\n');
                self.indent += 1;
                for (i, arm) in arms.iter().enumerate() {
                    self.flush_comments_before(arm.span.start, i > 0);
                    self.pad();
                    self.format_pattern(&arm.pattern);
                    self.out.push_str(" => ");
                    self.format_block(&arm.body);
                    self.emit_trailing_comment(arm.span.end);
                    self.out.push('\n');
                }
                self.flush_comments_before(span.end, !arms.is_empty());
                self.indent -= 1;
                self.pad();
                self.out.push('}');
            }
            Stmt::Return { value, .. } => {
                self.out.push_str("return");
                if let Some(v) = value {
                    self.out.push(' ');
                    self.format_expr(v);
                }
            }
            Stmt::Give { value, .. } => {
                self.out.push_str("give ");
                self.format_expr(value);
            }
            Stmt::Fail { value, .. } => {
                self.out.push_str("fail ");
                self.format_expr(value);
            }
            Stmt::Tailcall { callee, args, span } => {
                let _ = write!(self.out, "tailcall {callee}");
                self.format_call_args_paren(args, *span);
            }
            Stmt::Break(_) => self.out.push_str("break"),
            Stmt::Continue(_) => self.out.push_str("continue"),
            Stmt::Error(_) => {}
        }
    }

    fn format_pattern(&mut self, pat: &Pattern) {
        match pat {
            Pattern::Wildcard(_) => self.out.push('_'),
            Pattern::Bool(b, _) => self.out.push_str(if *b { "true" } else { "false" }),
            Pattern::Int(n, span) => {
                if let Some(raw) = self.raw_number(*span, TokenKind::IntLit) {
                    self.out.push_str(raw);
                } else {
                    let _ = write!(self.out, "{n}");
                }
            }
            Pattern::ConstIdent(name, _) => {
                self.out.push_str(name);
            }
            Pattern::Or(alts, _) => {
                for (i, a) in alts.iter().enumerate() {
                    if i > 0 {
                        self.out.push_str(" | ");
                    }
                    self.format_pattern(a);
                }
            }
            Pattern::Variant {
                enum_name,
                variant,
                bindings,
                ..
            } => {
                self.out.push_str(enum_name);
                if !variant.is_empty() {
                    let _ = write!(self.out, ".{variant}");
                }
                if !bindings.is_empty() {
                    let _ = write!(self.out, "({})", bindings.join(", "));
                }
            }
        }
    }

    fn format_call_args_paren(&mut self, args: &[CallArg], call_span: Span) {
        let lp = self.find_token_in(call_span.start, call_span.end, TokenKind::LParen);
        let has_inner_comment = lp.is_some_and(|l| self.has_comment_in(l.end, call_span.end));
        if !has_inner_comment {
            self.out.push('(');
            for (i, a) in args.iter().enumerate() {
                if i > 0 {
                    self.out.push_str(", ");
                }
                self.format_call_arg(a);
            }
            self.out.push(')');
            return;
        }
        self.out.push('(');
        if let Some(l) = lp {
            self.emit_trailing_comment(l.end);
        }
        self.out.push('\n');
        self.indent += 1;
        for a in args {
            self.flush_comments_before(a.span.start, false);
            self.pad();
            self.format_call_arg(a);
            self.out.push(',');
            self.emit_trailing_comment(a.span.end);
            self.out.push('\n');
        }
        self.flush_comments_before(call_span.end, false);
        self.indent -= 1;
        self.pad();
        self.out.push(')');
    }

    fn format_call_arg(&mut self, a: &CallArg) {
        if let Some(mode) = a.mode {
            let m = match mode {
                ParamMode::In => "in",
                ParamMode::Out => "out",
                ParamMode::InOut => "inout",
                ParamMode::Move => "move",
            };
            self.out.push_str(m);
            self.out.push(' ');
        }
        if let Some(lbl) = &a.label {
            self.out.push_str(lbl);
            self.out.push(':');
            if !a.punned {
                self.out.push(' ');
                self.format_expr(&a.value);
            }
        } else {
            self.format_expr(&a.value);
        }
    }

    // @ref LLP 0043.010#one-width-rule — a decimal must survive
    // formatting even when its rounded binary64 spelling would differ.
    fn raw_number(&self, span: Span, kind: TokenKind) -> Option<&'a str> {
        let idx = self.tokens.partition_point(|t| t.span.start < span.start);
        let tok = self.tokens.get(idx)?;
        if tok.kind == kind && tok.span == span {
            Some(tok.text(self.src))
        } else {
            None
        }
    }

    fn format_expr(&mut self, expr: &Expr) {
        match expr {
            Expr::Int(n, span) => {
                if let Some(raw) = self.raw_number(*span, TokenKind::IntLit) {
                    self.out.push_str(raw);
                } else {
                    let _ = write!(self.out, "{n}");
                }
            }
            Expr::Float(v, span) => {
                if let Some(raw) = self.raw_number(*span, TokenKind::FloatLit) {
                    self.out.push_str(raw);
                } else {
                    let _ = write!(self.out, "{v:?}");
                }
            }
            Expr::Bool(b, _) => self.out.push_str(if *b { "true" } else { "false" }),
            Expr::Byte(b, _) => match *b {
                b'\n' => self.out.push_str("b'\\n'"),
                b'\r' => self.out.push_str("b'\\r'"),
                b'\t' => self.out.push_str("b'\\t'"),
                0 => self.out.push_str("b'\\0'"),
                b'\\' => self.out.push_str("b'\\\\'"),
                b'\'' => self.out.push_str("b'\\''"),
                0x20..=0x7e => {
                    let _ = write!(self.out, "b'{}'", *b as char);
                }
                _ => {
                    let _ = write!(self.out, "b'\\x{b:02x}'");
                }
            },
            Expr::ByteStr(bs, _) => {
                self.out.push_str("b\"");
                for &b in bs {
                    match b {
                        b'\n' => self.out.push_str("\\n"),
                        b'\r' => self.out.push_str("\\r"),
                        b'\t' => self.out.push_str("\\t"),
                        b'\\' => self.out.push_str("\\\\"),
                        b'"' => self.out.push_str("\\\""),
                        0x20..=0x7e => self.out.push(b as char),
                        _ => {
                            let _ = write!(self.out, "\\x{b:02x}");
                        }
                    }
                }
                self.out.push('"');
            }
            Expr::Str(s, _) => {
                let _ = write!(self.out, "{s:?}");
            }
            Expr::Ident(s, _) => self.out.push_str(s),
            Expr::Paren(inner, _) => {
                self.out.push('(');
                self.format_expr(inner);
                self.out.push(')');
            }
            Expr::Unary { op, expr, .. } => {
                self.out.push(match op {
                    UnaryOp::Neg => '-',
                    UnaryOp::Not => '!',
                    UnaryOp::BitNot => '~',
                });
                self.format_expr(expr);
            }
            Expr::Binary { op, lhs, rhs, .. } => {
                self.format_expr(lhs);
                let s = match op {
                    BinOp::Add => " + ",
                    BinOp::Sub => " - ",
                    BinOp::Mul => " * ",
                    BinOp::Div => " / ",
                    BinOp::Rem => " % ",
                    BinOp::WrapAdd => " +% ",
                    BinOp::WrapSub => " -% ",
                    BinOp::WrapMul => " *% ",
                    BinOp::Eq => " == ",
                    BinOp::Ne => " != ",
                    BinOp::Lt => " < ",
                    BinOp::Le => " <= ",
                    BinOp::Gt => " > ",
                    BinOp::Ge => " >= ",
                    BinOp::And => " && ",
                    BinOp::Or => " || ",
                    BinOp::BitAnd => " & ",
                    BinOp::BitOr => " | ",
                    BinOp::BitXor => " ^ ",
                    BinOp::Shl => " << ",
                    BinOp::Shr => " >> ",
                };
                self.out.push_str(s);
                self.format_expr(rhs);
            }
            Expr::Field { base, field, .. } => {
                self.format_expr(base);
                let _ = write!(self.out, ".{field}");
            }
            Expr::Call { callee, args, span } => {
                self.format_expr(callee);
                self.format_call_args_paren(args, *span);
            }
            Expr::Try { expr, .. } => {
                self.out.push_str("try ");
                self.format_expr(expr);
            }
            Expr::With {
                binding,
                expr,
                body,
                ..
            } => {
                let _ = write!(self.out, "with {binding} = ");
                self.format_expr(expr);
                self.out.push(' ');
                self.format_block(body);
            }
            Expr::WhenIs {
                scrutinee,
                pattern,
                body,
                ..
            } => {
                self.out.push_str("when ");
                self.format_expr(scrutinee);
                self.out.push_str(" is ");
                self.format_pattern(pattern);
                self.out.push_str(" => ");
                self.format_expr(body);
            }
            Expr::Forall {
                vars, guard, body, ..
            } => {
                let _ = write!(self.out, "forall {} where ", vars.join(", "));
                self.format_expr(guard);
                self.out.push_str(" => ");
                self.format_expr(body);
            }
            Expr::Hole(_) => self.out.push('?'),
        }
    }
}
