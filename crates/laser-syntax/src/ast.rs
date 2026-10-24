//! The abstract syntax of Laser, as parsed from `.lsr` text.
//!
//! This is the contract between the parser (lane 1), the checker (lane 2),
//! the Pilot lowering (lane 3), and the canonical printer. Every node carries
//! a parse-local [`NodeId`] and a [`Span`]; sema tables are keyed by the id.
//! The grammar it encodes is LLP 0001.002 §16 with the amendments recorded
//! in LLP 0007. Keep this file free of behavior: it is data.
//!
//! @ref LLP 0001.002#16-grammar-sketch — the grammar this encodes
//! @ref LLP 0007#architecture — AST as the lane contract

use laser_core::{NodeId, Span};

// LANE-STUB: downstream sema/Pilot/CLI must handle Read, At, Projection/Patch,
// and Fn.param_modes/uses; the lane fence leaves those consumer edits to their owners.

/// An identifier with its span. Compare by `name`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ident {
    pub id: NodeId,
    pub span: Span,
    pub name: String,
}

/// `a.b.c` or `List<T>.empty` or `Value.Int`. Each segment may carry generic
/// arguments (`decode<Message>(…)`). `self` and `Self` are ordinary segments
/// with those names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Path {
    pub id: NodeId,
    pub span: Span,
    pub segments: Vec<PathSegment>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathSegment {
    pub name: Ident,
    pub args: Vec<Type>,
}

/// `#[name]`, `#[name(arg, …)]`. Arguments are identifiers, strings, or
/// integers; nothing richer is needed by the attributes v0 accepts
/// (`id`, `profile`, `derive`, `intrinsic`, `builtin`, `noescape`, `layout`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attr {
    pub id: NodeId,
    pub span: Span,
    pub name: Ident,
    pub args: Vec<AttrArg>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AttrArg {
    Ident(Ident),
    Str(Span, String),
    Int(Span, u64),
}

/// One parsed source file. `profile` is the module-level `#[profile(…)]`
/// attribute, which is only valid before the first item.
/// @ref LLP 0001.002#1-scope-conformance-and-profiles — module profile
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    pub id: NodeId,
    pub span: Span,
    pub file: laser_core::FileId,
    pub profile: Option<Attr>,
    pub items: Vec<Item>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub id: NodeId,
    pub span: Span,
    /// `///` doc comment lines, without the marker, in order.
    pub docs: Vec<String>,
    pub attrs: Vec<Attr>,
    pub is_pub: bool,
    pub kind: ItemKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ItemKind {
    Fn(FnDecl),
    Type(TypeDecl),
    Enum(EnumDecl),
    Trait(TraitDecl),
    Impl(ImplDecl),
    Resource(ResourceDecl),
    Const(ConstDecl),
    Import(ImportDecl),
    Test(TestDecl),
}

impl Item {
    /// The declared name, if the item kind has one (`impl`, `import`, and
    /// `test` do not).
    pub fn name(&self) -> Option<&Ident> {
        match &self.kind {
            ItemKind::Fn(f) => Some(&f.name),
            ItemKind::Type(t) => Some(&t.name),
            ItemKind::Enum(e) => Some(&e.name),
            ItemKind::Trait(t) => Some(&t.name),
            ItemKind::Resource(r) => Some(&r.name),
            ItemKind::Const(c) => Some(&c.name),
            ItemKind::Impl(_) | ItemKind::Import(_) | ItemKind::Test(_) => None,
        }
    }

    pub fn attr(&self, name: &str) -> Option<&Attr> {
        self.attrs.iter().find(|a| a.name.name == name)
    }
}

/// `fn name<generics>(params) -> Ret ! {effects} uses a, b requires e ensures e body`
/// @ref LLP 0001.002#45-functions-closures-and-effects — signature form
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FnDecl {
    pub name: Ident,
    pub is_async: bool,
    pub generics: Vec<GenericParam>,
    /// `self`, `inout self`, `own self`, or `read self` as the first parameter.
    pub self_param: Option<SelfParam>,
    pub params: Vec<Param>,
    pub ret: Option<Type>,
    /// `None` means the row was omitted (inferred for private items, an
    /// error for `pub`). `Some` with no effects is the explicit empty row `! {}`.
    pub effects: Option<EffectRow>,
    pub uses: Vec<Ident>,
    pub requires: Vec<Expr>,
    /// Inside `ensures`, `result` names the return value and `old(e)` an
    /// entry snapshot. @ref LLP 0001.002#12-tests-contracts-and-examples
    pub ensures: Vec<Expr>,
    pub decreases: Option<Expr>,
    pub body: FnBody,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelfParam {
    pub id: NodeId,
    pub span: Span,
    pub mode: ParamMode,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FnBody {
    Block(Block),
    /// The single token `todo`: a hole with a complete signature.
    /// @ref LLP 0001.002#33-item-states-and-holes
    Todo(Span),
    /// No body: a trait requirement, a resource signature, or a prelude
    /// item whose `#[intrinsic("…")]` attribute names the implementation.
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ParamMode {
    /// `x: T`: the caller keeps it; the callee reads through a view.
    Default,
    /// `inout x: T`: lent exclusively for the call.
    Inout,
    /// `own x: T`: consumed.
    Own,
    /// `read x: T`: read-only through this binding and everything reached from it.
    /// @ref LLP 0001.019#2-read-only-access-a-read-mode-enforced-by-what-the-scope-touched — permission mode
    Read,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Param {
    pub id: NodeId,
    pub span: Span,
    pub attrs: Vec<Attr>,
    pub mode: ParamMode,
    pub name: Ident,
    pub ty: Type,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GenericParam {
    pub id: NodeId,
    pub span: Span,
    pub name: Ident,
    /// `T: Codec + Eq` → the two paths.
    pub bounds: Vec<Path>,
}

/// `! {alloc, io} + E`. `plus` names generic effect variables added to the
/// row (`+ E` for a callback's effects).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EffectRow {
    pub id: NodeId,
    pub span: Span,
    pub effects: Vec<Ident>,
    pub plus: Vec<Ident>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Form {
    Object,
    Value,
    Frozen,
}

/// `value type Key = { bytes: List<u8> }`, `type Pair = (string, i53)`,
/// `type AccountId = u64 as newtype`, `type Name = string where …`, or an
/// opaque prelude type `#[builtin("list")] pub value type List<T>` (no `=`).
/// @ref LLP 0001.002#42-composite-types
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeDecl {
    pub name: Ident,
    /// The written form; `None` means the profile default applies.
    pub form: Option<Form>,
    pub generics: Vec<GenericParam>,
    pub def: TypeDef,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeDef {
    Record(Vec<Field>),
    /// @ref LLP 0001.019#3-data-shaping-two-generated-declaration-forms-and-one-derive — generated nominal records
    Projection {
        source: Path,
        fields: Vec<ShapeField>,
    },
    Patch {
        source: Path,
        fields: Vec<ShapeField>,
    },
    /// Any other right-hand side, including tuples, newtypes, and
    /// refinements, which are [`TypeKind`] variants.
    Alias(Type),
    /// No right-hand side; only legal with `#[builtin]` in the prelude.
    Opaque,
}

/// A selection in `A.{ name, name: target }` or `A.patch { name }`.
/// In projections the checker resolves `target` as a source field (rename)
/// or a projection type (nested projection); syntax does not choose by case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShapeField {
    pub id: NodeId,
    pub span: Span,
    pub name: Ident,
    pub target: Option<Ident>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    pub id: NodeId,
    pub span: Span,
    pub name: Ident,
    pub ty: Type,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnumDecl {
    pub name: Ident,
    pub generics: Vec<GenericParam>,
    pub variants: Vec<Variant>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Variant {
    pub id: NodeId,
    pub span: Span,
    pub name: Ident,
    pub payload: VariantPayload,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VariantPayload {
    Unit,
    Tuple(Vec<Type>),
    Record(Vec<Field>),
}

/// `trait A: B { type Item  fn f(self) -> Self.Item  fn g(x: i53) -> i53 { … } }`
/// @ref LLP 0001.002#46-generics-and-traits
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraitDecl {
    pub name: Ident,
    pub generics: Vec<GenericParam>,
    pub supertraits: Vec<Path>,
    pub items: Vec<TraitItem>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TraitItem {
    /// A required (no body) or provided (with body) method.
    Fn(Item),
    AssocType(Ident),
    /// Associated type declaration, including attributes and an optional default.
    Type(Item),
}

/// `impl<T: Eq> Codec for Message<T> { … }` or `impl Client { … }`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImplDecl {
    pub generics: Vec<GenericParam>,
    pub trait_: Option<Path>,
    pub for_type: Type,
    pub items: Vec<ImplItem>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImplItem {
    Fn(Item),
    AssocType(Ident, Type),
    /// Associated type declaration, including attributes and an optional definition.
    Type(Item),
}

/// `pub resource Subscription { registration: Handle<Watch>  fn close(own self) ! {io} }`
/// Fields come first, then signatures; bodies live in an `impl`. `close`
/// is required. @ref LLP 0001.002#88-resources
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceDecl {
    pub name: Ident,
    pub generics: Vec<GenericParam>,
    pub fields: Vec<Field>,
    pub signatures: Vec<Item>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConstDecl {
    pub name: Ident,
    pub ty: Option<Type>,
    pub value: Expr,
}

/// `import snapback.core.key.{encode, decode}` or `import snapback.core.key as key`.
/// @ref LLP 0001.002#3-modules-packages-and-visibility
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportDecl {
    pub module: Vec<Ident>,
    pub kind: ImportKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportKind {
    Names(Vec<Ident>),
    Alias(Ident),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestDecl {
    /// [inferred] Draft property blocks run only with --ghost.
    pub is_property: bool,
    pub name_span: Span,
    pub name: String,
    pub body: Block,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Type {
    pub id: NodeId,
    pub span: Span,
    pub kind: TypeKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeKind {
    /// `i53`, `List<T>`, `snapback.core.Key`, `Self`.
    Path(Path),
    /// `[]T` or `[]mut T`.
    View { mutable: bool, elem: Box<Type> },
    /// `[16]u8`.
    Array { len: u64, elem: Box<Type> },
    /// `(A, B)`; `()` is the unit type.
    Tuple(Vec<Type>),
    /// `fn(A, inout B) -> R ! {e} uses clock`; `async fn(…)` sets `is_async`.
    Fn {
        is_async: bool,
        params: Vec<Type>,
        /// One entry per parameter, including defaults; retains `params`' shape.
        param_modes: Vec<ParamMode>,
        ret: Option<Box<Type>>,
        effects: Option<EffectRow>,
        /// Omitted means unbounded, not empty. `uses {}` is explicitly empty.
        /// @ref LLP 0001.019#4-reusable-interfaces-seven-facets-hashed-with-authority-on-function-types — unknown default
        uses: Option<Vec<Ident>>,
    },
    /// A region annotation constructed by a consumer that already resolved it.
    /// Parsed `@name` annotations use `At`, since syntax cannot distinguish a
    /// region from a borrowed parameter. Retained for additive AST integration.
    Region { inner: Box<Type>, region: Ident },
    /// `T @name`, including `@self`, on any type. The checker resolves `name`
    /// as a region or parameter and checks whether the annotated type is legal.
    /// `[]T @p` annotates the whole view; `[](T @r)` annotates its element.
    /// @ref LLP 0001.019#1-zero-copy-apis-a-view-result-with-exactly-one-origin — unresolved origin
    At { inner: Box<Type>, name: Ident },
    /// `T where expr`, with `self` bound to the value in `expr`.
    Refined { inner: Box<Type>, pred: Box<Expr> },
    /// `T as newtype`.
    Newtype(Box<Type>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub id: NodeId,
    pub span: Span,
    /// The block's value is its last statement when that statement is an
    /// expression; otherwise unit. There is no `;` to say otherwise.
    /// @ref LLP 0001.002#2-lexical-structure — newline termination
    pub stmts: Vec<Stmt>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stmt {
    pub id: NodeId,
    pub span: Span,
    pub kind: StmtKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StmtKind {
    /// `let x = e`, `let mut x: T = e`, `let (a, b) = e`.
    Let {
        ghost: bool,
        mutable: bool,
        pat: Pattern,
        ty: Option<Type>,
        init: Expr,
    },
    /// `using sub = e`: a resource closed at block end.
    Using {
        name: Ident,
        init: Expr,
    },
    /// `provide caps.net as net, caps.clock as clock { … }`.
    Provide {
        bindings: Vec<ProvideBinding>,
        body: Block,
    },
    /// `region scratch { … }`.
    Region {
        name: Ident,
        body: Block,
    },
    /// `x = e`, `x.f = e`, `xs[i] = e`, `x += e`.
    Assign {
        target: Expr,
        op: Option<BinOp>,
        value: Expr,
    },
    /// `assert cond` or `assert cond, "message"`.
    Assert {
        cond: Expr,
        message: Option<Expr>,
    },
    Expr(Expr),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProvideBinding {
    pub id: NodeId,
    pub span: Span,
    pub value: Expr,
    pub name: Ident,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expr {
    pub id: NodeId,
    pub span: Span,
    pub kind: ExprKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExprKind {
    Lit(Lit),
    /// `` `seq ${m.seq}` ``.
    Template(Vec<TemplatePart>),
    /// A name, a variant, an associated function, or a module member.
    Path(Path),
    /// `e.name`.
    Field {
        base: Box<Expr>,
        name: Ident,
    },
    /// `e[i]`; indexing yields a place, not an owned value.
    Index {
        base: Box<Expr>,
        index: Box<Expr>,
    },
    /// `f(a, b)` where `f` is any expression; `Value.Int(1)` and
    /// `Frozen.new(x)` are calls whose callee is a path.
    Call {
        callee: Box<Expr>,
        args: Vec<Expr>,
    },
    /// `x.f(a)`; generic arguments on the method go in `turbofish`.
    MethodCall {
        receiver: Box<Expr>,
        method: Ident,
        turbofish: Vec<Type>,
        args: Vec<Expr>,
    },
    /// `Client { state, scope, net: n }`; shorthand fields have `value: None`.
    Record {
        path: Path,
        fields: Vec<FieldInit>,
    },
    /// `{ ..base, field: value }` preserves the base's nominal record type.
    /// @ref LLP 0001.018#32-lexical-structure-and-grammar — record update
    RecordUpdate {
        base: Box<Expr>,
        fields: Vec<FieldInit>,
    },
    /// `(a, b)`; `()` is unit.
    Tuple(Vec<Expr>),
    /// `[a, b]`: a `List<T>` literal; coerces to a view at a view parameter.
    List(Vec<Expr>),
    Unary {
        op: UnOp,
        expr: Box<Expr>,
    },
    Binary {
        op: BinOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
    /// `a..b` or `a..=b`.
    Range {
        lo: Box<Expr>,
        hi: Box<Expr>,
        inclusive: bool,
    },
    /// `e?`.
    Try(Box<Expr>),
    /// `x as i64`.
    Cast {
        expr: Box<Expr>,
        ty: Type,
    },
    Block(Block),
    If {
        cond: Box<Expr>,
        then: Block,
        else_: Option<Box<Expr>>,
    },
    Match {
        scrutinee: Box<Expr>,
        arms: Vec<Arm>,
    },
    For {
        label: Option<Ident>,
        pat: Pattern,
        iter: Box<Expr>,
        spec: LoopSpec,
        body: Block,
    },
    While {
        label: Option<Ident>,
        cond: Box<Expr>,
        spec: LoopSpec,
        body: Block,
    },
    Loop {
        label: Option<Ident>,
        body: Block,
    },
    /// `|x: i53| x + 1` or `|a, b| { … }`.
    Closure {
        params: Vec<ClosureParam>,
        body: Box<Expr>,
    },
    Await(Box<Expr>),
    Async(Block),
    Unsafe(Block),
    Return(Option<Box<Expr>>),
    Break {
        label: Option<Ident>,
        value: Option<Box<Expr>>,
    },
    Continue {
        label: Option<Ident>,
    },
}

/// [inferred] Draft runtime specification clauses; no proof is claimed.
/// @ref LLP 0002.000#p3-the-specification-is-what-humans-already-review-it-is-short-and-it-can-say-what-a-proof-needs
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LoopSpec {
    pub invariants: Vec<Expr>,
    pub decreases: Option<Box<Expr>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TemplatePart {
    Str(String),
    Expr(Expr),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldInit {
    pub id: NodeId,
    pub span: Span,
    pub name: Ident,
    pub value: Option<Expr>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosureParam {
    pub id: NodeId,
    pub span: Span,
    pub name: Ident,
    pub ty: Option<Type>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arm {
    pub id: NodeId,
    pub span: Span,
    pub pat: Pattern,
    pub guard: Option<Expr>,
    pub body: Expr,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lit {
    /// Digits as written, already parsed; `1_000` is 1000. The suffix-free
    /// literal's type is inferred, defaulting to `i53`.
    Int(u128),
    Float(FloatLit),
    Str(String),
    Bytes(Vec<u8>),
    Bool(bool),
    Unit,
}

/// Floats keep their text so the printer round-trips and comparisons stay
/// structural.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FloatLit {
    pub text: String,
}

impl FloatLit {
    pub fn value(&self) -> f64 {
        self.text.replace('_', "").parse().unwrap_or(f64::NAN)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UnOp {
    Neg,
    Not,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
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
    pub fn symbol(self) -> &'static str {
        match self {
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Mul => "*",
            BinOp::Div => "/",
            BinOp::Rem => "%",
            BinOp::Eq => "==",
            BinOp::Ne => "!=",
            BinOp::Lt => "<",
            BinOp::Le => "<=",
            BinOp::Gt => ">",
            BinOp::Ge => ">=",
            BinOp::And => "&&",
            BinOp::Or => "||",
            BinOp::BitAnd => "&",
            BinOp::BitOr => "|",
            BinOp::BitXor => "^",
            BinOp::Shl => "<<",
            BinOp::Shr => ">>",
        }
    }

    /// Rust precedence, higher binds tighter.
    pub fn precedence(self) -> u8 {
        match self {
            BinOp::Or => 1,
            BinOp::And => 2,
            BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => 3,
            BinOp::BitOr => 4,
            BinOp::BitXor => 5,
            BinOp::BitAnd => 6,
            BinOp::Shl | BinOp::Shr => 7,
            BinOp::Add | BinOp::Sub => 8,
            BinOp::Mul | BinOp::Div | BinOp::Rem => 9,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pattern {
    pub id: NodeId,
    pub span: Span,
    pub kind: PatternKind,
}

/// @ref LLP 0001.002#5-expressions-and-statements — pattern forms
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PatternKind {
    /// `_`.
    Wild,
    /// `x` or `x @ pat`.
    Binding {
        name: Ident,
        sub: Option<Box<Pattern>>,
    },
    Lit(Lit),
    /// `0..=9` or `0..9`; bounds are integer literals, possibly negated.
    Range {
        lo: i128,
        hi: i128,
        inclusive: bool,
    },
    /// A negative integer literal; magnitude remains exact through u128.
    NegativeInt(u128),
    Tuple(Vec<Pattern>),
    /// `Value.Null`, `None`, or a constant.
    Path(Path),
    /// `Value.Int(i)`, `Some(x)`.
    TupleStruct {
        path: Path,
        fields: Vec<Pattern>,
    },
    /// `{ id, rows, .. }` (type from context) or `Link.Ended { reason }`.
    Record {
        path: Option<Path>,
        fields: Vec<FieldPattern>,
        rest: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldPattern {
    pub id: NodeId,
    pub span: Span,
    pub name: Ident,
    /// `None` is the shorthand `{ id }` binding the field to `id`.
    pub pat: Option<Pattern>,
}

/// Every keyword, in one place, for the lexer and the printer.
/// @ref LLP 0001.002#2-lexical-structure — keyword list, plus `assert`,
/// `requires`, `ensures`, `const`, `todo` adopted by LLP 0007.
pub const KEYWORDS: &[&str] = &[
    "fn",
    "let",
    "mut",
    "pub",
    "type",
    "enum",
    "trait",
    "impl",
    "match",
    "if",
    "else",
    "for",
    "in",
    "while",
    "loop",
    "break",
    "continue",
    "return",
    "import",
    "module",
    "as",
    "async",
    "await",
    "region",
    "using",
    "resource",
    "test",
    "todo",
    "where",
    "own",
    "inout",
    "extern",
    "unsafe",
    "value",
    "object",
    "frozen",
    "uses",
    "provide",
    "self",
    "Self",
    "true",
    "false",
    "assert",
    "requires",
    "ensures",
    "const",
    "invariant",
    "decreases",
    "ghost",
    "property",
];
