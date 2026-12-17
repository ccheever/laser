//! Lossless green CST + typed AST for Laser v2 Beam syntax.
//!
//! @ref LLP 0011.000#2-locked-canonical-beam-grammar-ll1-lossless-cst — Beam grammar and CST

use crate::lexer::{Span, Token, TokenKind};

/// Parse diagnostic produced during CST/AST construction (all errors reported in one pass).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SyntaxError {
    pub code: &'static str,
    pub span: Span,
    pub message: String,
    pub hint: Option<String>,
}

/// Syntax node kinds in the lossless CST (every raw token including trivia is preserved).
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum SyntaxKind {
    File,
    UseDecl,
    RecordDecl,
    SumDecl,
    TypeAliasDecl,
    ExternDecl,
    ConstDecl,
    FnDecl,
    Attr,
    Block,
    Stmt,
    Expr,
    ErrorNode,
}

/// Completed-interval event recorded by the parser to build a lossless green tree.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct CstEvent {
    pub kind: SyntaxKind,
    pub start_tok: u32,
    pub end_tok: u32,
}

/// Lossless Concrete Syntax Tree guaranteeing `cst.text(src) == src` byte-for-byte.
#[derive(Clone, Debug)]
pub struct Cst {
    pub tokens: Vec<Token>,
    pub events: Vec<CstEvent>,
}

impl Cst {
    /// Reconstruct the exact original source text from the lossless token stream.
    pub fn text(&self, src: &str) -> String {
        let mut out = String::with_capacity(src.len());
        for t in &self.tokens {
            if t.kind != TokenKind::Eof {
                out.push_str(t.text(src));
            }
        }
        out
    }
}

#[derive(Clone, Debug)]
pub struct FileAst {
    pub items: Vec<Item>,
}

#[derive(Clone, Debug)]
pub struct Attr {
    pub name: String,
    pub arg: Option<String>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum Item {
    Use(UseDecl),
    Record(RecordDecl),
    Sum(SumDecl),
    TypeAlias(TypeAliasDecl),
    Extern(ExternDecl),
    Const(ConstDecl),
    Fn(FnDecl),
    /// Recovered invalid top-level tokens (Hazelnut-style total parse).
    Error(Span),
}

impl Item {
    pub fn span(&self) -> Span {
        match self {
            Item::Use(d) => d.span,
            Item::Record(d) => d.span,
            Item::Sum(d) => d.span,
            Item::TypeAlias(d) => d.span,
            Item::Extern(d) => d.span,
            Item::Const(d) => d.span,
            Item::Fn(d) => d.span,
            Item::Error(span) => *span,
        }
    }
}

#[derive(Clone, Debug)]
pub struct UseDecl {
    pub path: Vec<String>,
    pub symbols: Vec<String>,
    pub span: Span,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum RecordKind {
    Record,
    Slab,
    ReprC,
}

#[derive(Clone, Debug)]
pub struct FieldDecl {
    pub name: String,
    pub ty: TypeExpr,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct RecordDecl {
    pub attrs: Vec<Attr>,
    pub is_pub: bool,
    pub kind: RecordKind,
    pub name: String,
    pub type_params: Vec<GenericParam>,
    pub fields: Vec<FieldDecl>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct VariantDecl {
    pub name: String,
    pub fields: Vec<FieldDecl>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct SumDecl {
    pub attrs: Vec<Attr>,
    pub is_pub: bool,
    pub name: String,
    pub type_params: Vec<GenericParam>,
    pub variants: Vec<VariantDecl>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct GenericParam {
    pub name: String,
    /// `Some(ty)` for value/refinement binder `[n: u32]`, `None` for type param `[T]`.
    pub value_ty: Option<TypeExpr>,
    pub span: Span,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum ParamMode {
    In,
    Out,
    InOut,
    Move,
}

#[derive(Clone, Debug)]
pub struct Param {
    pub is_project: bool,
    pub mode: ParamMode,
    pub name: String,
    pub ty: TypeExpr,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct FacetItem {
    pub name: String,
    pub arg: Option<TypeExpr>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct TypeAliasDecl {
    pub attrs: Vec<Attr>,
    pub is_pub: bool,
    pub name: String,
    pub params: Vec<Param>,
    pub ret_ty: Option<TypeExpr>,
    pub facets: Vec<FacetItem>,
    pub target_ty: Option<TypeExpr>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct ExternDecl {
    pub attrs: Vec<Attr>,
    pub is_pub: bool,
    pub name: String,
    pub ty: TypeExpr,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct ConstDecl {
    pub attrs: Vec<Attr>,
    pub is_pub: bool,
    pub name: String,
    pub ty: TypeExpr,
    pub value: Expr,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct FnDecl {
    pub attrs: Vec<Attr>,
    pub is_pub: bool,
    pub name: String,
    pub generic_params: Vec<GenericParam>,
    pub params: Vec<Param>,
    pub ret_ty: Option<TypeExpr>,
    pub facets: Vec<FacetItem>,
    pub certify: Vec<String>,
    pub validated: Vec<Expr>,
    pub requires: Vec<Expr>,
    pub ensures: Vec<Expr>,
    /// Span strictly covering `fn ...` up to (excluding) body `{` for `--spec-lock`.
    pub header_span: Span,
    pub body: Block,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum TypeExpr {
    Named {
        name: String,
        args: Vec<TypeExpr>,
        span: Span,
    },
    /// Compile-time unsigned integer literal inside type arguments (e.g., `FixedArray[u8, 64]`).
    IntLit {
        val: u32,
        span: Span,
    },
    Refined {
        base: Box<TypeExpr>,
        binder: String,
        pred: Box<Expr>,
        span: Span,
    },
    Error(Span),
}

impl TypeExpr {
    pub fn span(&self) -> Span {
        match self {
            Self::Named { span, .. }
            | Self::IntLit { span, .. }
            | Self::Refined { span, .. }
            | Self::Error(span) => *span,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Block {
    pub stmts: Vec<Stmt>,
    pub span: Span,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum AssignOp {
    Eq,
    PlusEq,
    MinusEq,
    PlusPctEq,
    MinusPctEq,
}

#[derive(Clone, Debug)]
pub enum Stmt {
    Binding {
        is_mut: bool,
        name: String,
        ty: Option<TypeExpr>,
        value: Expr,
        span: Span,
    },
    Assign {
        target: Expr,
        op: AssignOp,
        value: Expr,
        span: Span,
    },
    Expr {
        expr: Expr,
        span: Span,
    },
    If {
        cond: Expr,
        then_block: Block,
        else_branch: Option<ElseBranch>,
        span: Span,
    },
    For {
        var: String,
        start: Expr,
        end: Expr,
        invariants: Vec<Expr>,
        body: Block,
        span: Span,
    },
    While {
        cond: Expr,
        invariants: Vec<Expr>,
        decreases: Option<Expr>,
        body: Block,
        span: Span,
    },
    With {
        binding: String,
        expr: Expr,
        body: Block,
        span: Span,
    },
    Match {
        scrutinee: Expr,
        arms: Vec<MatchArm>,
        span: Span,
    },
    Return {
        value: Option<Expr>,
        span: Span,
    },
    Give {
        value: Expr,
        span: Span,
    },
    Fail {
        value: Expr,
        span: Span,
    },
    Tailcall {
        callee: String,
        args: Vec<CallArg>,
        span: Span,
    },
    Break(Span),
    Continue(Span),
    Error(Span),
}

#[derive(Clone, Debug)]
pub enum ElseBranch {
    Block(Block),
    ElseIf(Box<Stmt>),
}

#[derive(Clone, Debug)]
pub struct MatchArm {
    pub pattern: Pattern,
    pub body: Block,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum Pattern {
    Wildcard(Span),
    Variant {
        enum_name: String,
        variant: String,
        bindings: Vec<String>,
        span: Span,
    },
    Int(i128, Span),
    /// Named scalar constant pattern in integer `match` (`OP_ADD => ...`).
    ConstIdent(String, Span),
    /// Multi-value integer/const alternative pattern (`0x40 | 0x41 | OP_FOO => ...`).
    Or(Vec<Pattern>, Span),
    Bool(bool, Span),
}

#[derive(Clone, Debug)]
pub struct CallArg {
    pub mode: Option<ParamMode>,
    pub label: Option<String>,
    /// True for punned form `pc:` or `inout vm:` where expression defaults to label ident.
    pub punned: bool,
    pub value: Expr,
    pub span: Span,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum UnaryOp {
    Neg,
    Not,
    BitNot,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    WrapAdd,
    WrapSub,
    WrapMul,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
}

impl BinOp {
    /// Precedence group for Beam's mandatory-parens-across-mixed-classes rule.
    pub const fn class(self) -> OpClass {
        match self {
            Self::Mul | Self::Div | Self::Rem | Self::WrapMul => OpClass::Mul,
            Self::Add | Self::Sub | Self::WrapAdd | Self::WrapSub => OpClass::Add,
            Self::BitAnd | Self::BitOr | Self::BitXor | Self::Shl | Self::Shr => OpClass::Bit,
            Self::Eq | Self::Ne | Self::Lt | Self::Le | Self::Gt | Self::Ge => OpClass::Cmp,
            Self::And => OpClass::LogAnd,
            Self::Or => OpClass::LogOr,
        }
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum OpClass {
    Mul,
    Add,
    Bit,
    Cmp,
    LogAnd,
    LogOr,
}

#[derive(Clone, Debug)]
pub enum Expr {
    Int(i128, Span),
    Float(f64, Span),
    Bool(bool, Span),
    Byte(u8, Span),
    ByteStr(Vec<u8>, Span),
    Str(String, Span),
    Ident(String, Span),
    Paren(Box<Expr>, Span),
    Unary {
        op: UnaryOp,
        expr: Box<Expr>,
        span: Span,
    },
    Binary {
        op: BinOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
        span: Span,
    },
    Field {
        base: Box<Expr>,
        field: String,
        span: Span,
    },
    Call {
        callee: Box<Expr>,
        args: Vec<CallArg>,
        span: Span,
    },
    Try {
        expr: Box<Expr>,
        span: Span,
    },
    With {
        binding: String,
        expr: Box<Expr>,
        body: Block,
        span: Span,
    },
    /// Brace-free contract pattern implication: `when <expr> is <Pat> => <cond>`
    WhenIs {
        scrutinee: Box<Expr>,
        pattern: Pattern,
        body: Box<Expr>,
        span: Span,
    },
    /// Quantified contract expression: `forall i[, j] where <guard> => <body>`
    Forall {
        vars: Vec<String>,
        guard: Box<Expr>,
        body: Box<Expr>,
        span: Span,
    },
    /// Hazelnut empty/recovered hole `?` or syntax error.
    Hole(Span),
}

impl Expr {
    pub fn span(&self) -> Span {
        match self {
            Self::Int(_, s)
            | Self::Float(_, s)
            | Self::Bool(_, s)
            | Self::Byte(_, s)
            | Self::ByteStr(_, s)
            | Self::Str(_, s)
            | Self::Ident(_, s)
            | Self::Paren(_, s)
            | Self::Unary { span: s, .. }
            | Self::Binary { span: s, .. }
            | Self::Field { span: s, .. }
            | Self::Call { span: s, .. }
            | Self::Try { span: s, .. }
            | Self::With { span: s, .. }
            | Self::WhenIs { span: s, .. }
            | Self::Forall { span: s, .. }
            | Self::Hole(s) => *s,
        }
    }
}
