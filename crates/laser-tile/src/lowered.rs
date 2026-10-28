//! Inspectable last-stage threadgroup program. No statement contains source text.
//!
//! Indices are signed 64-bit values; memory is a flat, element-indexed array.
//! F16/BF16 storage contains raw u16 encodings. Q4 storage is a byte array.
//! Scalar expressions are pure, including the numeric conversion helpers.
//! Matrix operations are collective over complete 32-lane SIMD groups;
//! CooperativeMatmul explicitly declares its multi-group participation scope.

use crate::{Access, Binary, ElementType, TileType};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScalarType {
    Index,
    F32,
    I32,
    U32,
    U16,
    U8,
    /// Four fp32 registers, with componentwise arithmetic.
    F32x4,
    U8x4,
}

impl ScalarType {
    pub fn storage(element: ElementType) -> Self {
        match element {
            ElementType::F32 => Self::F32,
            ElementType::F16 | ElementType::BF16 => Self::U16,
            ElementType::I32 => Self::I32,
            ElementType::U8 | ElementType::Q4B32 => Self::U8,
        }
    }
    pub fn bytes(self) -> usize {
        match self {
            Self::F32x4 => 16,
            Self::U8x4 => 4,
            Self::Index => 8,
            Self::F32 | Self::I32 | Self::U32 => 4,
            Self::U16 => 2,
            Self::U8 => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Builtin {
    ProgramId(usize),
    ThreadIndex,
    SimdGroupIndex,
    SimdLaneIndex,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndexOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Less,
    GreaterEqual,
    And,
    BitAnd,
    BitOr,
    ShiftLeft,
    ShiftRight,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expression {
    /// Index evaluated through an unsigned 32-bit MSL temporary, then widened
    /// back to the signed 64-bit index type before further arithmetic. TC3
    /// proves 0 <= value <= u32::MAX, so the narrowing never truncates.
    Index32(Box<Self>),
    /// Fixed numeric/vector operations. Memory operands remain inspectable.
    Numeric(Box<crate::gemv_ir::Numeric>),
    Int(i64),
    F32Bits(u32),
    Variable(String),
    Builtin(Builtin),
    Index {
        op: IndexOp,
        lhs: Box<Self>,
        rhs: Box<Self>,
    },
    Load {
        buffer: String,
        index: Box<Self>,
    },
    Cast {
        to: ScalarType,
        value: Box<Self>,
    },
    Convert {
        from: ElementType,
        to: ElementType,
        value: Box<Self>,
    },
    Arithmetic {
        op: Binary,
        element: ElementType,
        lhs: Box<Self>,
        rhs: Box<Self>,
    },
    Select {
        condition: Box<Self>,
        yes: Box<Self>,
        no: Box<Self>,
    },
}

impl Expression {
    pub fn int(n: usize) -> Self {
        Self::Int(n as i64)
    }
    pub fn var(name: &str) -> Self {
        Self::Variable(name.into())
    }
    pub fn index(self, op: IndexOp, rhs: Self) -> Self {
        Self::Index {
            op,
            lhs: Box::new(self),
            rhs: Box::new(rhs),
        }
    }
    pub fn load(buffer: &str, index: Self) -> Self {
        Self::Load {
            buffer: buffer.into(),
            index: Box::new(index),
        }
    }
    pub fn cast(self, to: ScalarType) -> Self {
        Self::Cast {
            to,
            value: Box::new(self),
        }
    }
    pub fn convert(self, from: ElementType, to: ElementType) -> Self {
        Self::Convert {
            from,
            to,
            value: Box::new(self),
        }
    }
    pub fn arithmetic(self, op: Binary, element: ElementType, rhs: Self) -> Self {
        Self::Arithmetic {
            op,
            element,
            lhs: Box::new(self),
            rhs: Box::new(rhs),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceBuffer {
    pub name: String,
    /// The corresponding host/IR binding name.
    pub binding: String,
    pub element: ElementType,
    pub shape: [usize; 2],
    pub access: Access,
    /// Optional output-tile ownership from the validated tile IR. The checker
    /// verifies final addresses against it; this is not a trusted certificate.
    pub output_tile: Option<[usize; 2]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThreadgroupBuffer {
    pub name: String,
    pub element: ScalarType,
    pub len: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatrixElement {
    F16,
    F32,
}

/// A row-major rectangular memory footprint in logical element coordinates.
/// `bounds` is the underlying allocation's [rows, columns]; `shape` is the
/// accessed rectangle. Coordinates outside bounds read as zero / do not write.
/// Physical address is `(origin[0]+r)*bounds[1] + origin[1]+c`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TensorRegion {
    pub buffer: String,
    pub space: MemorySpace,
    pub element: ElementType,
    pub bounds: [usize; 2],
    pub origin: [Expression; 2],
    pub shape: [usize; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemorySpace {
    Device,
    Threadgroup,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatmulLowering {
    Scalar,
    Simdgroup,
    Mpp,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Instruction {
    Prefill(Box<crate::prefill_ir::PrefillInstruction>),
    Layer(crate::layer_ir::LayerInstruction),
    Attention(crate::attention_lower::AttentionInstruction),
    /// Synchronous fp32 sum over each declared complete 32-lane SIMD group.
    /// `input` is an existing numeric local; defines `result` in every lane.
    /// The schedule reference uses five simultaneous butterfly rounds with
    /// XOR partners 16, 8, 4, 2, 1 (one rounded fp32 add per round). There are
    /// no memory effects. MSL `simd_sum`'s vendor-selected tree is trusted only
    /// within the declared gamma envelope, not as bit-exact tree refinement.
    SimdSum {
        result: String,
        input: String,
        participants: crate::collective::Participants,
    },
    Let {
        name: String,
        ty: ScalarType,
        value: Expression,
    },
    Assign {
        name: String,
        value: Expression,
    },
    Store {
        buffer: String,
        index: Expression,
        value: Expression,
    },
    /// `index = start; index < end; index += step`. All bounds are expressions
    /// so TC3 can distinguish per-thread loops from threadgroup-uniform loops.
    For {
        index: String,
        start: Expression,
        end: Expression,
        step: Expression,
        body: Vec<Self>,
    },
    If {
        condition: Expression,
        then_body: Vec<Self>,
        else_body: Vec<Self>,
    },
    /// A full threadgroup execution and threadgroup-memory fence.
    Barrier,
    /// Synchronous MPP matmul2d collective, entered by every lane in SIMD
    /// groups 0..simdgroups (exactly the dispatched groups, currently four).
    /// Reads lhs[M,K], rhs[K,N], and accumulator[M,N] if present; writes
    /// result[M,N]. Every footprint is the TensorRegion rectangle intersected
    /// with its allocation bounds, in ELEMENTS (f16/bf16: 2 bytes, f32: 4).
    /// No other program-visible buffers are touched. Absent accumulator means
    /// zero initialization. Shapes must agree on M/N/K. This operation supports
    /// FULL K regions only: lhs.origin[1] = rhs.origin[0] = Int(0), and
    /// lhs.shape[1] = lhs.bounds[1] = rhs.shape[0] = rhs.bounds[0]. Origins
    /// on M/N must be nonnegative and inside allocation bounds; only the far
    /// M/N edges may be clipped. Bounds/extents/coordinates fit signed i32.
    /// These are checker obligations: dynamic MPP K comes from the sliced
    /// tensor extent, and arbitrary K sub-slices are NOT supported. The printer
    /// asserts the full-K invariant so malformed public IR cannot silently
    /// print a broader footprint. Result is fp32; relaxed_precision is false.
    /// The vendor owns lane-to-element assignment, so accesses belong to the
    /// collective, never to individual lanes. No threadgroup fence is implied:
    /// explicit Barrier nodes must order surrounding shared-memory producers
    /// and consumers. The instruction has no hidden user-level K loop or
    /// barrier; vendor-internal implementation remains trusted.
    CooperativeMatmul {
        simdgroups: usize,
        lhs: Box<TensorRegion>,
        rhs: Box<TensorRegion>,
        accumulator: Option<Box<TensorRegion>>,
        result: Box<TensorRegion>,
    },
    MatrixDeclare {
        name: String,
        element: MatrixElement,
    },
    /// Reads an 8x8 row-major footprint, collectively, without transposition.
    MatrixLoad {
        matrix: String,
        buffer: String,
        offset: Expression,
        stride: usize,
        element: MatrixElement,
    },
    /// Writes an 8x8 f32 footprint, collectively, without transposition.
    MatrixStore {
        matrix: String,
        buffer: String,
        offset: Expression,
        stride: usize,
    },
    MatrixMultiplyAccumulate {
        result: String,
        lhs: String,
        rhs: String,
        accumulator: String,
    },
}

/// Schedule inputs to lowering, independent of the tile IR's size parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoweringOptions {
    pub threads_per_threadgroup: usize,
    /// MPP requires four complete SIMD groups and eligible operand/tile types.
    /// Ineligible matrix schedules fall back to the ordered scalar path.
    /// Any choice but `Scalar` also enables the fused q4 GEMV for its
    /// recognized graph; `Scalar` keeps every sum in reference order.
    pub matmul: MatmulLowering,
}

impl LoweringOptions {
    /// The decision between matrices and scalars in the generic lowering.
    /// Its envelope uses this predicate; fused q4 GEMV shares gemv::plan.
    pub fn matmul_uses_matrices(&self, a: TileType, b: TileType) -> bool {
        let eligible = match self.matmul {
            MatmulLowering::Scalar => false,
            MatmulLowering::Simdgroup => {
                self.threads_per_threadgroup.is_multiple_of(32)
                    && a.element.is_float()
                    && b.element.is_float()
            }
            MatmulLowering::Mpp => crate::mpp::eligible(*self, a, b),
        };
        eligible
            && [a.shape[0], a.shape[1], b.shape[1]]
                .iter()
                .all(|n| n.is_multiple_of(8))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThreadgroupProgram {
    pub entry: String,
    pub grid: [usize; 2],
    pub options: LoweringOptions,
    pub device_buffers: Vec<DeviceBuffer>,
    pub threadgroup_buffers: Vec<ThreadgroupBuffer>,
    pub body: Vec<Instruction>,
}

impl ThreadgroupProgram {
    pub fn matrix_operations(&self) -> usize {
        fn count(body: &[Instruction]) -> usize {
            body.iter()
                .map(|s| match s {
                    Instruction::MatrixMultiplyAccumulate { .. }
                    | Instruction::CooperativeMatmul { .. } => 1,
                    Instruction::For { body, .. } => count(body),
                    Instruction::If {
                        then_body,
                        else_body,
                        ..
                    } => count(then_body) + count(else_body),
                    _ => 0,
                })
                .sum()
        }
        count(&self.body)
    }
    pub fn threadgroup_bytes(&self) -> usize {
        self.threadgroup_buffers
            .iter()
            .map(|b| b.len * b.element.bytes())
            .sum()
    }
}
