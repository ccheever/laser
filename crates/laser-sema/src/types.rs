//! The resolved type representation shared by sema and Pilot.
//! @ref LLP 0001.002#4-types — the type vocabulary

use crate::tables::DefId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IntKind {
    I8,
    I16,
    I32,
    I64,
    U8,
    U16,
    U32,
    U64,
    /// `[-(2^53-1), 2^53-1]`; the default type of an unconstrained literal.
    I53,
    /// `[0, 2^53-1]`; lengths, indices, capacities.
    Size,
}

impl IntKind {
    pub fn name(self) -> &'static str {
        match self {
            IntKind::I8 => "i8",
            IntKind::I16 => "i16",
            IntKind::I32 => "i32",
            IntKind::I64 => "i64",
            IntKind::U8 => "u8",
            IntKind::U16 => "u16",
            IntKind::U32 => "u32",
            IntKind::U64 => "u64",
            IntKind::I53 => "i53",
            IntKind::Size => "size",
        }
    }

    pub fn from_name(s: &str) -> Option<IntKind> {
        Some(match s {
            "i8" => IntKind::I8,
            "i16" => IntKind::I16,
            "i32" => IntKind::I32,
            "i64" => IntKind::I64,
            "u8" => IntKind::U8,
            "u16" => IntKind::U16,
            "u32" => IntKind::U32,
            "u64" => IntKind::U64,
            "i53" => IntKind::I53,
            "size" => IntKind::Size,
            _ => return None,
        })
    }

    /// Inclusive range, exact on every target.
    pub fn range(self) -> (i128, i128) {
        match self {
            IntKind::I8 => (i8::MIN as i128, i8::MAX as i128),
            IntKind::I16 => (i16::MIN as i128, i16::MAX as i128),
            IntKind::I32 => (i32::MIN as i128, i32::MAX as i128),
            IntKind::I64 => (i64::MIN as i128, i64::MAX as i128),
            IntKind::U8 => (0, u8::MAX as i128),
            IntKind::U16 => (0, u16::MAX as i128),
            IntKind::U32 => (0, u32::MAX as i128),
            IntKind::U64 => (0, u64::MAX as i128),
            IntKind::I53 => (-((1i128 << 53) - 1), (1i128 << 53) - 1),
            IntKind::Size => (0, (1i128 << 53) - 1),
        }
    }

    pub fn is_signed(self) -> bool {
        matches!(
            self,
            IntKind::I8 | IntKind::I16 | IntKind::I32 | IntKind::I64 | IntKind::I53
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FloatKind {
    F32,
    F64,
}

/// Effects, as a small set. @ref LLP 0001.002#9-effects-and-capabilities
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Effect {
    Alloc,
    Io,
    Async,
    Block,
    Nondet,
    Trap,
}

impl Effect {
    pub const ALL: [Effect; 6] = [
        Effect::Alloc,
        Effect::Io,
        Effect::Async,
        Effect::Block,
        Effect::Nondet,
        Effect::Trap,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Effect::Alloc => "alloc",
            Effect::Io => "io",
            Effect::Async => "async",
            Effect::Block => "block",
            Effect::Nondet => "nondet",
            Effect::Trap => "trap",
        }
    }

    pub fn from_name(s: &str) -> Option<Effect> {
        Effect::ALL.into_iter().find(|e| e.name() == s)
    }
}

/// A set of effects plus the generic effect variables (`+ E`) it carries.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct EffectSet {
    pub effects: Vec<Effect>,
    pub vars: Vec<DefId>,
}

impl EffectSet {
    pub fn empty() -> EffectSet {
        EffectSet::default()
    }

    pub fn contains(&self, e: Effect) -> bool {
        self.effects.contains(&e)
    }

    pub fn insert(&mut self, e: Effect) {
        if !self.effects.contains(&e) {
            self.effects.push(e);
            self.effects.sort();
        }
    }

    pub fn union(&self, other: &EffectSet) -> EffectSet {
        let mut out = self.clone();
        for e in &other.effects {
            out.insert(*e);
        }
        for v in &other.vars {
            if !out.vars.contains(v) {
                out.vars.push(*v);
            }
        }
        out
    }

    /// Effects in `self` that `other` does not declare; the basis of
    /// `E_EFFECT_NOT_DECLARED`.
    pub fn minus(&self, other: &EffectSet) -> Vec<Effect> {
        self.effects
            .iter()
            .copied()
            .filter(|e| !other.contains(*e))
            .collect()
    }
}

/// A resolved type. Nominal types point at their declaration; builtin
/// library types (`List`, `Map`, `Option`, …) are declarations too, created
/// by sema's builtin table, so Pilot recognizes them through `DefInfo`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Ty {
    Bool,
    Int(IntKind),
    Float(FloatKind),
    Str,
    Bytes,
    Unit,
    Never,
    Tuple(Vec<Ty>),
    Array(u64, Box<Ty>),
    /// `[]T` or `[]mut T`; second-class.
    View {
        mutable: bool,
        elem: Box<Ty>,
    },
    Fn {
        is_async: bool,
        params: Vec<Ty>,
        // LANE-STUB(i3-cli): preserve/render these two fields in query.rs,
        // session_types.rs and session_compile.rs when integrating the shared type.
        param_modes: Vec<laser_syntax::ast::ParamMode>,
        ret: Box<Ty>,
        effects: EffectSet,
        /// None is unbounded; Some([]) explicitly excludes captured authority.
        uses: Option<Vec<String>>,
    },
    /// A record, enum, resource, newtype, refinement, or builtin, with its
    /// generic arguments in declaration order.
    Adt {
        def: DefId,
        args: Vec<Ty>,
    },
    /// A generic parameter in scope.
    Param(DefId),
    /// `T @r`, with the region's binding.
    Region {
        inner: Box<Ty>,
        region: DefId,
    },
    /// `Self` inside a trait; replaced by the implementing type at impls.
    SelfTy,
    /// An inference variable; never escapes sema.
    Infer(u32),
    /// The type of an expression that failed to check; suppresses cascades.
    Error,
}

impl Ty {
    pub fn unit() -> Ty {
        Ty::Unit
    }

    pub fn is_error(&self) -> bool {
        matches!(self, Ty::Error)
    }

    pub fn adt(def: DefId, args: Vec<Ty>) -> Ty {
        Ty::Adt { def, args }
    }
}
