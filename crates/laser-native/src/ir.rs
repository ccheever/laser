//! The native IR: a checked program with representation and ownership made
//! explicit, so the C and Rust emitters print the same decisions instead of
//! each re-deriving them from the AST and sema tables.
//! @ref LLP 0001.018#2-decisions-this-specification-fixes — decision 37 measures two emitters of one IR

use laser_sema::types::IntKind;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Ty {
    Unit,
    Bool,
    Int(IntKind),
    F64,
    Str,
    Bytes,
    List(Box<Ty>),
    /// `[]T`: a borrowed range, passed by value as a pointer and a length.
    View(Box<Ty>),
    Tuple(Vec<Ty>),
    Option(Box<Ty>),
    Result(Box<Ty>, Box<Ty>),
    /// A user enum, by index into `Program::enums`.
    Enum(usize),
    /// A `value` record, by index into `Program::records`: a nominal tuple.
    Record(usize),
    /// A handle to an `object` record's shared, reference-counted cell, by
    /// index into `Program::records`. Copying the handle aliases the cell;
    /// equality is identity. A field projection on a handle crosses it.
    Object(usize),
    /// The prelude's `Utf8Error.InvalidAt { offset }`.
    Utf8Error,
    /// The capability record `main` receives, and its console; both carry no
    /// data natively because the host supplies the authority.
    Caps,
    Console,
    Env,
    Args,
    Fs,
    Dir,
    ReadFile,
    Never,
}

impl Ty {
    /// Plain data: copied bit for bit, never cloned or dropped.
    pub fn is_scalar(&self) -> bool {
        matches!(
            self,
            Ty::Unit
                | Ty::Bool
                | Ty::Int(_)
                | Ty::F64
                | Ty::View(_)
                | Ty::Utf8Error
                | Ty::Never
                | Ty::Caps
                | Ty::Console
                | Ty::Env
                | Ty::Args
                | Ty::Fs
        )
    }
}

/// Fields in declaration order; the IR addresses them by position.
#[derive(Clone, Debug)]
pub struct RecordDef {
    pub name: String,
    pub fields: Vec<(String, Ty)>,
    /// An `object` record: values of it are `Ty::Object` handles.
    pub object: bool,
}

#[derive(Clone, Debug)]
pub struct EnumDef {
    pub name: String,
    pub variants: Vec<(String, Vec<Ty>)>,
}

/// How a local holds its value. `Ref` and `MutRef` locals alias a value owned
/// elsewhere: default- and `inout`-mode parameters, and bindings made while
/// matching or iterating a borrowed value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    Owned,
    Ref,
    MutRef,
}

#[derive(Clone, Debug)]
pub struct Local {
    pub name: String,
    pub ty: Ty,
    pub hold: Hold,
}

pub type LocalId = usize;

#[derive(Clone, Debug)]
pub struct Function {
    pub name: String,
    pub params: Vec<LocalId>,
    pub locals: Vec<Local>,
    pub ret: Ty,
    /// Index in `params` of the input named by a view result's `@origin`.
    pub view_origin: Option<usize>,
    pub body: Block,
    /// `read`-mode bindings that hold objects: each object first reached
    /// through one is reserved for reading until the function returns
    /// (LLP 0001.019 §2).
    pub read_scoped: Vec<LocalId>,
}

#[derive(Clone, Debug)]
pub struct Test {
    pub def: laser_sema::DefId,
    pub name: String,
    pub locals: Vec<Local>,
    pub body: Block,
}

#[derive(Clone, Debug)]
pub struct Program {
    pub records: Vec<RecordDef>,
    pub enums: Vec<EnumDef>,
    pub functions: Vec<Function>,
    pub tests: Vec<Test>,
    /// `fn main(caps: Caps)`, by index into `functions`.
    pub main: Option<usize>,
    /// False only after lowering proved there are no dynamic reservations
    /// anywhere in the closed program. Hand-built IR defaults conservatively.
    pub reservations: bool,
}

impl Default for Program {
    fn default() -> Self {
        Self {
            records: vec![],
            enums: vec![],
            functions: vec![],
            tests: vec![],
            main: None,
            reservations: true,
        }
    }
}

impl Program {
    pub fn has_resource(&self, t: &Ty) -> bool {
        fn visit(p: &Program, t: &Ty, seen: &mut std::collections::HashSet<Ty>) -> bool {
            if !seen.insert(t.clone()) {
                return false;
            }
            match t {
                Ty::ReadFile => true,
                Ty::Option(t) => visit(p, t, seen),
                Ty::Result(t, e) => visit(p, t, seen) || visit(p, e, seen),
                Ty::Tuple(ts) => ts.iter().any(|t| visit(p, t, seen)),
                Ty::Record(_) => p.field_tys(t).iter().any(|t| visit(p, t, seen)),
                Ty::Enum(i) => p.enums[*i]
                    .variants
                    .iter()
                    .any(|(_, ts)| ts.iter().any(|t| visit(p, t, seen))),
                _ => false,
            }
        }
        visit(self, t, &mut std::collections::HashSet::new())
    }
    /// An enum payload that would close an inline value cycle needs owned
    /// indirection. Lists and object handles already break such cycles.
    // @ref LLP 0007#q3-parser-native--2026-10-23 — P48: one shared representation decision
    pub fn indirect(&self, owner: &Ty, payload: &Ty) -> bool {
        fn reaches(
            p: &Program,
            t: &Ty,
            owner: &Ty,
            seen: &mut std::collections::HashSet<Ty>,
        ) -> bool {
            if t == owner {
                return true;
            }
            if !seen.insert(t.clone()) {
                return false;
            }
            match t {
                Ty::Tuple(ts) => ts.iter().any(|t| reaches(p, t, owner, seen)),
                Ty::Record(_) => p.field_tys(t).iter().any(|t| reaches(p, t, owner, seen)),
                Ty::Enum(i) => p.enums[*i]
                    .variants
                    .iter()
                    .any(|(_, ts)| ts.iter().any(|t| reaches(p, t, owner, seen))),
                Ty::Option(t) => reaches(p, t, owner, seen),
                Ty::Result(a, b) => reaches(p, a, owner, seen) || reaches(p, b, owner, seen),
                _ => false,
            }
        }
        matches!(owner, Ty::Enum(_))
            && reaches(self, payload, owner, &mut std::collections::HashSet::new())
    }

    /// Positional component types of a tuple, record, or object; empty otherwise.
    pub fn field_tys(&self, t: &Ty) -> Vec<Ty> {
        match t {
            Ty::Tuple(ts) => ts.clone(),
            Ty::Record(i) | Ty::Object(i) => self.records[*i]
                .fields
                .iter()
                .map(|(_, t)| t.clone())
                .collect(),
            _ => vec![],
        }
    }

    /// The type each projection of `place` starts from, root first.
    pub fn steps(&self, root: &Ty, place: &Place) -> Vec<Ty> {
        let mut ty = root.clone();
        let mut out = vec![];
        for proj in &place.proj {
            out.push(ty.clone());
            ty = match (proj, &ty) {
                (Proj::Index(_), Ty::List(e) | Ty::View(e)) => (**e).clone(),
                (Proj::TupleField(n), t) => self.field_tys(t)[*n].clone(),
                _ => Ty::Unit,
            };
        }
        out
    }

    /// Where `place` last crosses an object handle: the number of leading
    /// projections that name the handle. The projections after it are the
    /// path inside the object that reservations and their checks compare.
    pub fn crossing(&self, root: &Ty, place: &Place) -> Option<usize> {
        self.steps(root, place)
            .iter()
            .rposition(|t| matches!(t, Ty::Object(_)))
    }
}

/// Pilot's dynamic reservations (`place.rs`), held on paths inside objects.
/// Value places need none: the checker rules out aliasing them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resv {
    /// Conflicts with writes; an `inout`-free read argument or a record
    /// update's base.
    Read,
    /// Conflicts with reads and writes; an `inout` argument.
    Exclusive,
    /// Conflicts with structural writes and with writes at or above the
    /// iterated path; a `for` over an object's collection.
    Iteration,
}

#[derive(Clone, Debug)]
pub struct Block {
    pub stmts: Vec<Stmt>,
    pub tail: Option<Box<Expr>>,
}

#[derive(Clone, Debug)]
pub enum Stmt {
    Let(Pat, Expr),
    /// An optional scalar local captures the old value for compound assignment
    /// after place validation, before the RHS, without evaluating indices twice.
    Assign(Place, Expr, Option<LocalId>),
    Expr(Expr),
    Assert(Expr),
}

#[derive(Clone, Debug)]
pub struct Place {
    pub root: LocalId,
    pub proj: Vec<Proj>,
    /// The type at the end of the projection.
    pub ty: Ty,
}

#[derive(Clone, Debug)]
pub enum Proj {
    /// Bounds-checked element of a list or view; the index is a `size`.
    Index(Box<Expr>),
    /// A tuple or record field, by position.
    TupleField(usize),
}

/// What reading a place does with its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Use {
    /// Scalar copy.
    Copy,
    /// Ownership leaves the place, which sema has proved is not read again.
    Move,
    /// A deep copy, because the place keeps its value.
    Clone,
}

#[derive(Clone, Debug)]
pub struct Expr {
    pub ty: Ty,
    pub kind: ExprKind,
}

#[derive(Clone, Debug)]
pub enum ExprKind {
    Int(i128),
    Float(f64),
    Bool(bool),
    Str(String),
    /// A `b"…"` literal.
    Bytes(Vec<u8>),
    Unit,
    Read(Place, Use),
    /// A shared reference to a place, for a default-mode parameter or an
    /// operand that is only inspected.
    Borrow(Place),
    /// A shared reference to a temporary that lives to the end of the statement.
    BorrowTemp(Box<Expr>),
    BorrowMut(Place),
    /// A view of a whole list (or of another view) held in a place or a temporary.
    ViewOf(Box<Expr>),
    Call(usize, Vec<Expr>),
    Builtin(Builtin, Vec<Expr>),
    Variant(usize, Vec<Expr>),
    /// A tuple or record value (as `Expr::ty` says), fields in declaration order.
    Tuple(Vec<Expr>),
    List(Vec<Expr>),
    /// Checked integer arithmetic; `kind` is the operand type.
    Arith(ArithOp, IntKind, Box<Expr>, Box<Expr>),
    FloatArith(ArithOp, Box<Expr>, Box<Expr>),
    FloatNeg(Box<Expr>),
    FloatCast(Box<Expr>),
    /// Comparison through references; scalars compare by value.
    Compare(CmpOp, Box<Expr>, Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
    Neg(IntKind, Box<Expr>),
    /// Checked conversion to `to`; traps outside its range.
    Cast(IntKind, Box<Expr>),
    If(Box<Expr>, Block, Option<Block>),
    /// The scrutinee is owned (bindings take its parts) or a reference
    /// (bindings alias it), as `Pat` bindings record through their locals.
    Match(Box<Expr>, Vec<Arm>),
    Block(Block),
    While(Option<String>, Box<Expr>, Block),
    Loop(Option<String>, Block),
    /// `for` over a half-open or inclusive integer range.
    ForRange(Option<String>, LocalId, Box<Expr>, Box<Expr>, bool, Block),
    /// `for` over a list or view; `owned` consumes a temporary list.
    ForEach(Option<String>, Pat, Box<Expr>, bool, Block),
    Return(Option<Box<Expr>>),
    Break(Option<String>),
    Continue(Option<String>),
    /// Ends the process with Pilot's trap code: a reached hole, a failed contract.
    Trap(&'static str, &'static str),
    /// A call argument (a `Borrow` or `BorrowMut` of a place that crosses an
    /// object handle): checked, then reserved until the enclosing `Call` or
    /// `Builtin` returns.
    Reserved(Resv, Box<Expr>),
    /// An access Pilot refuses at this point in evaluation: it traps, and the
    /// inner expression is never evaluated. C still emits the inner
    /// expression, unreachable, so the surrounding code stays well typed.
    Trapped(&'static str, &'static str, Box<Expr>),
    /// Reserves the path inside the object `handle` names (unchecked, as
    /// Pilot's iteration and record-update reservations are) while the inner
    /// expression runs, including across any jump out of it.
    Guard(Resv, Place, Vec<Proj>, Box<Expr>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArithOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CmpOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Clone, Debug)]
pub struct Arm {
    pub pat: Pat,
    pub guard: Option<Expr>,
    pub body: Expr,
}

#[derive(Clone, Debug)]
pub enum Pat {
    Wild,
    Bind(LocalId),
    Int(i128),
    Bool(bool),
    Str(String),
    Range(i128, i128, bool),
    /// Every field of a tuple or record, by position.
    Tuple(Vec<Pat>),
    /// Variant index of the scrutinee's enum, `Option`, or `Result`.
    Variant(usize, Vec<Pat>),
}

/// Library operations the slice uses, after receiver modes are decided.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Builtin {
    ListEmpty,
    /// (list: mut ref, item: owned)
    ListPush,
    ListExtend,
    /// Byte source is borrowed; the leaf operation copies before returning.
    ByteExtend,
    ListClear,
    ListReverse,
    BytesGet,
    ListJoin,
    ListLast,
    ListPop,
    /// (list: ref, start: size, end: size) -> owned copy of start..end
    ListSlice,
    /// (list or view: ref) -> size
    Len,
    /// (string: ref) -> bytes
    StrBytes,
    StrStripPrefix,
    StrStripSuffix,
    StrSlice,
    BytesSlice,
    /// (bytes: ref) -> List<u8>
    BytesToList,
    /// (list: owned) -> bytes
    BytesFromList,
    /// (bytes: owned) -> Result<string, Utf8Error>
    StrFromUtf8,
    /// (option: ref) -> bool
    IsNone,
    IsSome,
    /// (value: ref) -> owned copy
    Clone,
    /// (console, text: ref)
    Print,
    EnvGet,
    ArgsList,
    FsReadDir,
    DirRead,
    DirOpenRead,
    FileReadLine,
    FileReadLineInto,
    FileRead,
    FileClose,
    /// (integer) -> decimal string
    IntToString,
    FloatToString,
    FloatIsNan,
    NumberFromInt,
    NumberToFloat,
    JsonPrint,
    /// (a: ref, b: ref) -> string
    StrConcat,
    /// (a: owned, b: ref) -> string, reusing the consumed buffer's capacity.
    StrAppend,
    /// Evaluate all suffix references before taking the replaced string.
    StrAppendPlace,
    StrSplit,
    StrRepeat,
    StrStartsWith,
    StrEndsWith,
    /// (view) -> an owned copy of its elements, as `List<T>` or `bytes`
    ViewToList,
    /// (integer: owned) -> Option<destination>, without narrowing the input
    IntTryFrom(IntKind),
    /// An integer method on owned operands; the receiver's kind is the
    /// first operand's type.
    Int(IntOp),
}

/// Pilot's integer library (`numbers.rs`), operand by operand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntOp {
    /// -> Option<T>; `None` outside the range or on division by zero.
    CheckedAdd,
    CheckedSub,
    CheckedMul,
    CheckedDiv,
    /// Clamped to the range.
    SaturatingAdd,
    SaturatingSub,
    /// Modulo the range's width, which for `i53` is 2^54 - 1.
    WrappingAdd,
    WrappingSub,
    WrappingMul,
    Abs,
    Min,
    Max,
    /// Traps `E_DIVIDE_BY_ZERO` on zero.
    DivFloor,
    RemEuclid,
    /// -> u32, over the value's 64-bit two's-complement form.
    Popcount,
    Ctz,
    Clz,
}

impl IntOp {
    pub fn name(self) -> &'static str {
        match self {
            IntOp::CheckedAdd => "checked_add",
            IntOp::CheckedSub => "checked_sub",
            IntOp::CheckedMul => "checked_mul",
            IntOp::CheckedDiv => "checked_div",
            IntOp::SaturatingAdd => "saturating_add",
            IntOp::SaturatingSub => "saturating_sub",
            IntOp::WrappingAdd => "wrapping_add",
            IntOp::WrappingSub => "wrapping_sub",
            IntOp::WrappingMul => "wrapping_mul",
            IntOp::Abs => "abs",
            IntOp::Min => "min",
            IntOp::Max => "max",
            IntOp::DivFloor => "div_floor",
            IntOp::RemEuclid => "rem_euclid",
            IntOp::Popcount => "popcount",
            IntOp::Ctz => "ctz",
            IntOp::Clz => "clz",
        }
    }

    pub fn from_name(name: &str) -> Option<IntOp> {
        use IntOp::*;
        [
            CheckedAdd,
            CheckedSub,
            CheckedMul,
            CheckedDiv,
            SaturatingAdd,
            SaturatingSub,
            WrappingAdd,
            WrappingSub,
            WrappingMul,
            Abs,
            Min,
            Max,
            DivFloor,
            RemEuclid,
            Popcount,
            Ctz,
            Clz,
        ]
        .into_iter()
        .find(|op| op.name() == name)
    }

    pub fn arity(self) -> usize {
        match self {
            IntOp::Abs | IntOp::Popcount | IntOp::Ctz | IntOp::Clz => 1,
            _ => 2,
        }
    }

    pub fn checked(self) -> bool {
        matches!(
            self,
            IntOp::CheckedAdd | IntOp::CheckedSub | IntOp::CheckedMul | IntOp::CheckedDiv
        )
    }
}
