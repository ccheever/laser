use std::collections::BTreeMap;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: &'static str,
    pub message: String,
}

impl Diagnostic {
    pub(crate) fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for Diagnostic {}

pub type Result<T> = std::result::Result<T, Diagnostic>;
pub type Parameters = BTreeMap<String, i64>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElementType {
    F32,
    F16,
    BF16,
    I32,
    U8,
    Q4B32,
}

impl ElementType {
    pub fn is_float(self) -> bool {
        matches!(self, Self::F32 | Self::F16 | Self::BF16)
    }
}

impl fmt::Display for ElementType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::F32 => "f32",
            Self::F16 => "f16",
            Self::BF16 => "bf16",
            Self::I32 => "i32",
            Self::U8 => "u8",
            Self::Q4B32 => "q4b32",
        })
    }
}

/// Multiplication is affine only when at least one operand is constant after
/// schedule instantiation. `CeilDiv` is restricted to compile-time expressions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expr {
    Int(i64),
    Name(String),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    CeilDiv(Box<Expr>, Box<Expr>),
}

pub type ShapeExpr = [Expr; 2];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Read,
    Write,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BufferParam {
    pub name: String,
    pub element: ElementType,
    /// Q4B32 columns count blocks, not unpacked weights.
    pub shape: ShapeExpr,
    pub access: Access,
    /// Required exactly for write buffers, defining ownership by program id.
    pub tile: Option<ShapeExpr>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileType {
    pub element: ElementType,
    pub shape: [usize; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Binary {
    Add,
    Sub,
    Mul,
    Div,
    Max,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reduction {
    Sum,
    Max,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op {
    /// Named batch-one GQA primitive; its device implementation has two dispatches.
    AttendDecode(DecodeAttention),
    Splat {
        element: ElementType,
        shape: ShapeExpr,
        literal: String,
    },
    Load {
        buffer: String,
        origin: ShapeExpr,
        shape: ShapeExpr,
        masked: bool,
        padding: Option<String>,
    },
    Binary {
        op: Binary,
        lhs: String,
        rhs: String,
    },
    Convert {
        value: String,
        to: ElementType,
    },
    Reduce {
        op: Reduction,
        value: String,
        axis: usize,
    },
    /// The accumulator operand is the starting value, not a post-product add.
    Matmul {
        lhs: String,
        rhs: String,
        init: String,
        accumulator: ElementType,
    },
    DequantQ4B32 {
        value: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodeAttention {
    pub query: String,
    pub kcache: String,
    pub vcache: String,
    pub len: Expr,
    pub splits: Expr,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Carry {
    pub argument: String,
    pub initial: String,
    pub result: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Statement {
    Let {
        name: String,
        op: Op,
    },
    Store {
        buffer: String,
        origin: ShapeExpr,
        value: String,
        masked: bool,
    },
    For {
        index: String,
        start: Expr,
        end: Expr,
        carries: Vec<Carry>,
        body: Vec<Statement>,
        yields: Vec<String>,
    },
}

// @ref LLP 0010#574-if-the-tile-compiler-is-built — one instance owns one output tile;
// tile extents stay named schedule parameters rather than optimizer heuristics.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kernel {
    pub name: String,
    /// All compile-time constants, including problem sizes and schedule sizes.
    pub parameters: Vec<String>,
    pub buffers: Vec<BufferParam>,
    pub grid: ShapeExpr,
    pub body: Vec<Statement>,
}
