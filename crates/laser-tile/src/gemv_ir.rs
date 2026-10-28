//! Fixed register operations used by q4 GEMV. These are data, never control.
use crate::collective::Participants;
use crate::lowered::{Expression as X, IndexOp, ScalarType, ThreadgroupProgram};
use crate::{Access, Diagnostic, ElementType, Result};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Numeric {
    Layer(crate::layer_ir::LayerNumeric),
    /// Four contiguous device elements. Q4 bytes use packed_uchar4 (alignment
    /// 1); fp32 uses float4 (alignment 16). TC3 checks offset alignment;
    /// device buffer bases must be 16-byte aligned, as in the host driver.
    Load4 {
        buffer: String,
        index: X,
        element: ElementType,
    },
    /// Little-endian fp16 at two consecutive byte addresses, widened to fp32.
    /// Offset must be even, checked by TC3; the device buffer base is aligned.
    HalfLoad { buffer: String, index: X },
    /// Four fp32 components, evaluated independently in array order.
    Pack4([X; 4]),
    /// Exact fp32 `scale * (nibble - 8)` on each packed byte's low/high nibble.
    Dequant4 { bytes: X, scale: X, high: bool },
    /// Componentwise IEEE fp32 fused multiply-add, one rounding per component.
    Fma { lhs: X, rhs: X, accumulator: X },
    /// Three rounded fp32 additions, exactly `(x + y) + (z + w)`.
    Horizontal4(X),
    /// Select one component 0..3 without rounding or conversion.
    Component4 { value: X, component: usize },
}

impl Numeric {
    /// Complete memory/data walk for TC3. Packed reads expand to their exact
    /// storage-element addresses, so alignment casts cannot hide overreads.
    pub(crate) fn operands(&self) -> Vec<X> {
        match self {
            Self::Layer(n) => n.operands(),
            Self::Load4 { buffer, index, .. } | Self::HalfLoad { buffer, index } => {
                let count = if matches!(self, Self::HalfLoad { .. }) {
                    2
                } else {
                    4
                };
                (0..count)
                    .map(|j| X::load(buffer, index.clone().index(IndexOp::Add, X::int(j))))
                    .collect()
            }
            Self::Pack4(xs) => xs.to_vec(),
            Self::Dequant4 { bytes, scale, .. } => vec![bytes.clone(), scale.clone()],
            Self::Fma {
                lhs,
                rhs,
                accumulator,
            } => vec![lhs.clone(), rhs.clone(), accumulator.clone()],
            Self::Horizontal4(value) | Self::Component4 { value, .. } => vec![value.clone()],
        }
    }
}

pub(crate) fn validate_numeric(n: &Numeric, program: &ThreadgroupProgram) -> Result<()> {
    let (buffer, element) = match n {
        Numeric::Component4 { component, .. } if *component > 3 => {
            return Err(Diagnostic::new(
                "E_CHECK_PATTERN",
                "vector component must be in 0..4",
            ));
        }
        Numeric::Load4 {
            buffer,
            element: ElementType::F32,
            ..
        } => (buffer, ScalarType::F32),
        Numeric::Load4 {
            buffer,
            element: ElementType::U8,
            ..
        }
        | Numeric::HalfLoad { buffer, .. } => (buffer, ScalarType::U8),
        Numeric::Load4 { .. } => {
            return Err(Diagnostic::new(
                "E_CHECK_PATTERN",
                "vector load supports f32 or packed bytes",
            ));
        }
        _ => return Ok(()),
    };
    if program.device_buffers.iter().any(|b| {
        b.name == *buffer && b.access == Access::Read && ScalarType::storage(b.element) == element
    }) {
        Ok(())
    } else {
        Err(Diagnostic::new(
            "E_CHECK_PATTERN",
            "packed load requires a device read buffer of matching storage type",
        ))
    }
}

pub(crate) fn validate_sum(participants: Participants) -> Result<()> {
    if participants == Participants::SimdGroup {
        Ok(())
    } else {
        Err(Diagnostic::new(
            "E_CHECK_COLLECTIVE",
            "simd_sum reduces each SIMD group independently; a cross-group set is invalid",
        ))
    }
}

pub(crate) fn print_numeric(n: &Numeric, e: fn(&X) -> String) -> String {
    match n {
        Numeric::Layer(n) => n.print(e),
        Numeric::Load4 {
            buffer,
            index,
            element,
        } => {
            let (cast, packed) = if *element == ElementType::F32 {
                ("float4", "float4")
            } else {
                ("uchar4", "packed_uchar4")
            };
            format!(
                "{cast}(*reinterpret_cast<device const {packed}*>(&{buffer}[{}]))",
                e(index)
            )
        }
        Numeric::HalfLoad { buffer, index } => format!(
            "float(*reinterpret_cast<device const half*>(&{buffer}[{0}]))",
            e(index)
        ),
        Numeric::Pack4(xs) => format!(
            "float4({}, {}, {}, {})",
            e(&xs[0]),
            e(&xs[1]),
            e(&xs[2]),
            e(&xs[3])
        ),
        Numeric::Dequant4 { bytes, scale, high } => {
            let q = if *high {
                format!("({} >> uchar4(4))", e(bytes))
            } else {
                format!("({} & uchar4(15))", e(bytes))
            };
            format!("(float4(int4({q}) - int4(8)) * {})", e(scale))
        }
        Numeric::Fma {
            lhs,
            rhs,
            accumulator,
        } => format!("fma({}, {}, {})", e(lhs), e(rhs), e(accumulator)),
        Numeric::Component4 { value, component } => format!("({})[{}]", e(value), component),
        Numeric::Horizontal4(value) => {
            let v = e(value);
            format!("(({v}.x + {v}.y) + ({v}.z + {v}.w))")
        }
    }
}

/// Reference tree for Instruction::SimdSum. Every round reads the previous
/// round, including in the upper half; all 32 lanes receive a reduced value.
pub fn simd_sum_reference(mut lanes: [f32; 32]) -> [f32; 32] {
    for mask in [16, 8, 4, 2, 1] {
        let previous = lanes;
        for lane in 0..32 {
            lanes[lane] = previous[lane] + previous[lane ^ mask];
        }
    }
    lanes
}
