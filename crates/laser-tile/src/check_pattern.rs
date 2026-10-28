//! Structural membership and dependency checks, including unreachable code.
use super::check::{Work, error};
use super::check_affine::{Checked, Region};
use crate::Access;
use crate::collective::{self, Participants};
use crate::lowered::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Scope {
    Threadgroup,
    SimdGroup,
    Lane,
}

#[derive(Clone, Copy)]
enum Value {
    Attention,
    Index { scope: Scope, varying: bool },
    Data,
    Matrix(MatrixElement),
}
impl Value {
    fn index(self) -> Checked<(Scope, bool)> {
        match self {
            Self::Index { scope, varying } => Ok((scope, varying)),
            _ => Err(error(
                "E_CHECK_PATTERN",
                "memory data, numeric casts, and matrix values cannot control execution or index memory",
            )),
        }
    }
}

fn name(name: &str) -> Checked<()> {
    if crate::text::valid_name(name) && !name.starts_with("tile_") && !name.starts_with("__") {
        Ok(())
    } else {
        Err(error(
            "E_CHECK_PATTERN",
            format!("invalid or reserved lowered identifier '{name}'"),
        ))
    }
}

pub(super) fn validate(program: &ThreadgroupProgram, work: &mut Work) -> Checked<Region> {
    // Entry names deliberately use the printer's tile_ prefix.
    if !crate::text::valid_name(&program.entry) {
        return Err(error("E_CHECK_PATTERN", "invalid kernel entry identifier"));
    }
    if !(1..=1024).contains(&program.options.threads_per_threadgroup) {
        return Err(error(
            "E_CHECK_PATTERN",
            "threadgroup size must be in 1..=1024",
        ));
    }
    if program
        .grid
        .iter()
        .any(|&d| d == 0 || d > u32::MAX as usize)
        || program.device_buffers.len() > 31
    {
        return Err(error(
            "E_CHECK_PATTERN",
            "grid must be positive u32 extents; at most 31 device buffers",
        ));
    }
    let mut buffers = BTreeSet::new();
    let mut bindings = BTreeSet::new();
    for b in &program.device_buffers {
        name(&b.name)?;
        if !buffers.insert(b.name.clone()) || !bindings.insert(b.binding.clone()) {
            return Err(error(
                "E_CHECK_PATTERN",
                "duplicate device name or host binding (aliasing is outside the pattern)",
            ));
        }
        let bytes = if b.element == crate::ElementType::Q4B32 {
            18
        } else {
            ScalarType::storage(b.element).bytes()
        };
        if b.shape.contains(&0)
            || b.shape[0]
                .checked_mul(b.shape[1])
                .and_then(|n| n.checked_mul(bytes))
                .is_none_or(|n| n > isize::MAX as usize)
        {
            return Err(error(
                "E_CHECK_BOUNDS",
                format!("invalid device allocation '{}'", b.name),
            ));
        }
        if let Some(tile) = b.output_tile
            && (b.access != Access::Write
                || tile.contains(&0)
                || tile.iter().any(|&n| n > i64::MAX as usize)
                || program.grid != [b.shape[0].div_ceil(tile[0]), b.shape[1].div_ceil(tile[1])])
        {
            return Err(error(
                "E_CHECK_OWNERSHIP",
                format!(
                    "buffer '{}': ownership tile does not match output grid",
                    b.name
                ),
            ));
        }
    }
    let mut bytes = 0usize;
    for b in &program.threadgroup_buffers {
        name(&b.name)?;
        if !buffers.insert(b.name.clone()) || b.len == 0 {
            return Err(error(
                "E_CHECK_PATTERN",
                format!("duplicate or empty threadgroup buffer '{}'", b.name),
            ));
        }
        bytes = b
            .len
            .checked_mul(b.element.bytes())
            .and_then(|n| bytes.checked_add(n))
            .ok_or_else(|| error("E_CHECK_BOUNDS", "threadgroup allocation overflow"))?;
    }
    if bytes > 32768 {
        return Err(error(
            "E_CHECK_BOUNDS",
            "threadgroup allocation exceeds the frozen 32 KiB pattern",
        ));
    }
    let mut p = Pattern {
        program,
        buffers,
        work,
    };
    p.block(
        &program.body,
        &BTreeMap::new(),
        Scope::Threadgroup,
        "body",
        0,
    )?;
    Ok([
        [0, program.grid[0] as i64 - 1],
        [0, program.grid[1] as i64 - 1],
    ])
}

struct Pattern<'a> {
    program: &'a ThreadgroupProgram,
    buffers: BTreeSet<String>,
    work: &'a mut Work,
}

impl Pattern<'_> {
    fn fresh(&self, env: &mut BTreeMap<String, Value>, n: &str, value: Value) -> Checked<()> {
        name(n)?;
        if self.buffers.contains(n) || env.insert(n.into(), value).is_some() {
            return Err(error(
                "E_CHECK_PATTERN",
                format!("duplicate or shadowed identifier '{n}'"),
            ));
        }
        Ok(())
    }
    fn buffer(&self, n: &str, write: bool) -> Checked<()> {
        if self.program.threadgroup_buffers.iter().any(|b| b.name == n) {
            return Ok(());
        }
        if let Some(b) = self.program.device_buffers.iter().find(|b| b.name == n) {
            if (b.access == Access::Write) == write {
                return Ok(());
            }
            return Err(error(
                "E_CHECK_PATTERN",
                format!(
                    "device buffer '{n}' must be exclusively {}",
                    if write { "writable" } else { "readable" }
                ),
            ));
        }
        Err(error("E_CHECK_PATTERN", format!("unknown buffer '{n}'")))
    }
    fn expr(
        &mut self,
        x: &Expression,
        env: &BTreeMap<String, Value>,
        depth: usize,
    ) -> Checked<Value> {
        self.work.tick(1)?;
        if depth > 64 {
            return Err(error("E_CHECK_LIMIT", "expression nesting exceeds 64"));
        }
        use Expression::*;
        Ok(match x {
            Index32(value) => {
                let value = self.expr(value, env, depth + 1)?;
                value.index()?;
                value
            }
            Numeric(n) => {
                crate::gemv_ir::validate_numeric(n, self.program)
                    .map_err(crate::check::Failure::from)?;
                for operand in n.operands() {
                    self.expr(&operand, env, depth + 1)?;
                }
                Value::Data
            }
            Int(_) => Value::Index {
                scope: Scope::Threadgroup,
                varying: false,
            },
            F32Bits(_) => Value::Data,
            Variable(n) => *env
                .get(n)
                .ok_or_else(|| error("E_CHECK_PATTERN", format!("undefined variable '{n}'")))?,
            Builtin(b) => Value::Index {
                scope: match b {
                    self::Builtin::ProgramId(0 | 1) => Scope::Threadgroup,
                    self::Builtin::ProgramId(_) => {
                        return Err(error("E_CHECK_PATTERN", "program id axis must be 0 or 1"));
                    }
                    self::Builtin::SimdGroupIndex => Scope::SimdGroup,
                    _ => Scope::Lane,
                },
                varying: true,
            },
            Index { op, lhs, rhs } => {
                let left = self.expr(lhs, env, depth + 1)?;
                let right = self.expr(rhs, env, depth + 1)?;
                match (left, right) {
                    (
                        Value::Index {
                            scope: a,
                            varying: av,
                        },
                        Value::Index {
                            scope: b,
                            varying: bv,
                        },
                    ) => {
                        if *op == IndexOp::Mul && av && bv {
                            return Err(error(
                                "E_CHECK_PATTERN",
                                "index multiplication requires an integer constant coefficient",
                            ));
                        }
                        if matches!(op, IndexOp::Div | IndexOp::Rem) && bv {
                            return Err(error(
                                "E_CHECK_PATTERN",
                                "index division/remainder requires a constant divisor",
                            ));
                        }
                        if matches!(
                            op,
                            IndexOp::BitAnd
                                | IndexOp::BitOr
                                | IndexOp::ShiftLeft
                                | IndexOp::ShiftRight
                        ) {
                            Value::Data
                        } else {
                            Value::Index {
                                scope: a.max(b),
                                varying: av || bv,
                            }
                        }
                    }
                    _ => Value::Data,
                }
            }
            Load { buffer, index } => {
                self.buffer(buffer, false)?;
                self.expr(index, env, depth + 1)?.index()?;
                Value::Data
            }
            Cast {
                to: ScalarType::Index,
                value,
            } => {
                let v = self.expr(value, env, depth + 1)?;
                v.index()?;
                v
            }
            Cast { value, .. } | Convert { value, .. } => {
                self.expr(value, env, depth + 1)?;
                Value::Data
            }
            Arithmetic { lhs, rhs, .. } => {
                self.expr(lhs, env, depth + 1)?;
                self.expr(rhs, env, depth + 1)?;
                Value::Data
            }
            Select { condition, yes, no } => {
                let (s, v) = self.expr(condition, env, depth + 1)?.index()?;
                let a = self.expr(yes, env, depth + 1)?;
                let b = self.expr(no, env, depth + 1)?;
                match (a, b) {
                    (
                        Value::Index {
                            scope: sa,
                            varying: va,
                        },
                        Value::Index {
                            scope: sb,
                            varying: vb,
                        },
                    ) => Value::Index {
                        scope: s.max(sa).max(sb),
                        varying: v || va || vb,
                    },
                    _ => Value::Data,
                }
            }
        })
    }
    fn matrix(
        env: &BTreeMap<String, Value>,
        name: &str,
        element: Option<MatrixElement>,
    ) -> Checked<()> {
        match env.get(name) {
            Some(Value::Matrix(e)) if element.is_none_or(|wanted| wanted == *e) => Ok(()),
            _ => Err(error(
                "E_CHECK_PATTERN",
                format!("undeclared or mistyped matrix '{name}'"),
            )),
        }
    }
    fn block(
        &mut self,
        body: &[Instruction],
        outer: &BTreeMap<String, Value>,
        control: Scope,
        path: &str,
        depth: usize,
    ) -> Checked<()> {
        if depth > 64 {
            return Err(error("E_CHECK_LIMIT", "statement nesting exceeds 64"));
        }
        let mut env = outer.clone();
        for (i, stmt) in body.iter().enumerate() {
            self.work.tick(1)?;
            let site = format!("{path}/{i}");
            let result = (|| {
                use Instruction::*;
                match stmt {
                    Prefill(a) => crate::prefill_check::validate(a, self.program, control == Scope::Threadgroup)?,
                    Layer(a) => {
                        for name in crate::layer_ir::declarations(a, self.program)? {
                            self.fresh(&mut env, &name, Value::Data)?;
                        }
                    }
                    Attention(a) => {
                        if let Some(name) = crate::attention_check::declaration(a, |name| {
                            matches!(env.get(name), Some(Value::Attention))
                        })? {
                            self.fresh(&mut env, name, Value::Attention)?;
                        }
                    }
                    SimdSum {
                        result,
                        input,
                        participants,
                    } => {
                        crate::gemv_ir::validate_sum(*participants)
                            .map_err(crate::check::Failure::from)?;
                        if !matches!(env.get(input), Some(Value::Data)) {
                            return Err(error(
                                "E_CHECK_PATTERN",
                                "SIMD sum requires a numeric local",
                            ));
                        }
                        self.fresh(&mut env, result, Value::Data)?;
                    }
                    Let { name, ty, value } => {
                        let v = self.expr(value, &env, 0)?;
                        self.fresh(
                            &mut env,
                            name,
                            if *ty == ScalarType::Index {
                                v.index()?;
                                v
                            } else {
                                Value::Data
                            },
                        )?;
                    }
                    Assign { name, value } => {
                        if !matches!(env.get(name), Some(Value::Data)) {
                            return Err(error(
                                "E_CHECK_PATTERN",
                                format!("only numeric data locals are mutable ('{name}')"),
                            ));
                        }
                        self.expr(value, &env, 0)?;
                    }
                    Store {
                        buffer,
                        index,
                        value,
                    } => {
                        self.buffer(buffer, true)?;
                        self.expr(index, &env, 0)?.index()?;
                        self.expr(value, &env, 0)?;
                    }
                    For {
                        index,
                        start,
                        end,
                        step,
                        body,
                    } => {
                        for x in [start, end, step] {
                            if self.expr(x, &env, 0)?.index()?.0 != Scope::Threadgroup {
                                return Err(error(
                                    "E_CHECK_UNIFORMITY",
                                    "loop bounds must be threadgroup-uniform",
                                ));
                            }
                        }
                        let mut nested = env.clone();
                        self.fresh(
                            &mut nested,
                            index,
                            Value::Index {
                                scope: Scope::Threadgroup,
                                varying: true,
                            },
                        )?;
                        self.block(body, &nested, control, &site, depth + 1)?;
                    }
                    If {
                        condition,
                        then_body,
                        else_body,
                    } => {
                        let s = control.max(self.expr(condition, &env, 0)?.index()?.0);
                        self.block(then_body, &env, s, &format!("{site}/then"), depth + 1)?;
                        self.block(else_body, &env, s, &format!("{site}/else"), depth + 1)?;
                    }
                    Barrier if control != Scope::Threadgroup => {
                        return Err(error(
                            "E_CHECK_UNIFORMITY",
                            "threadgroup barrier under thread- or SIMD-group-dependent control",
                        ));
                    }
                    Barrier => (),
                    MatrixDeclare { name, element } => {
                        self.fresh(&mut env, name, Value::Matrix(*element))?
                    }
                    CooperativeMatmul { .. } => {
                        crate::collective_mpp::validate(self.program, stmt, |origin| {
                            if self.expr(origin, &env, 0)?.index()?.0 != Scope::Threadgroup {
                                return Err(error(
                                    "E_CHECK_COLLECTIVE",
                                    "MPP tensor origin must be threadgroup-uniform",
                                ));
                            }
                            Ok(())
                        })?;
                    }
                    MatrixLoad {
                        matrix,
                        buffer,
                        element,
                        ..
                    } => {
                        Self::matrix(&env, matrix, Some(*element))?;
                        // The current direct printer spells a threadgroup pointer cast.
                        if !self
                            .program
                            .threadgroup_buffers
                            .iter()
                            .any(|b| b.name == *buffer)
                        {
                            return Err(error(
                                "E_CHECK_PATTERN",
                                "SIMD matrix load printer requires threadgroup memory",
                            ));
                        }
                    }
                    MatrixStore { matrix, .. } => {
                        Self::matrix(&env, matrix, Some(MatrixElement::F32))?
                    }
                    MatrixMultiplyAccumulate {
                        result,
                        lhs,
                        rhs,
                        accumulator,
                    } => {
                        for n in [result, accumulator] {
                            Self::matrix(&env, n, Some(MatrixElement::F32))?;
                        }
                        for n in [lhs, rhs] {
                            Self::matrix(&env, n, None)?;
                        }
                    }
                }
                if let Some(op) = collective::operation(stmt) {
                    let allowed = match op.participants {
                        Participants::SimdGroup => Scope::SimdGroup,
                        Participants::SimdGroupSet { .. } => Scope::Threadgroup,
                    };
                    if control > Scope::SimdGroup {
                        return Err(error(
                            "E_CHECK_COLLECTIVE",
                            "collective operation under partial-participant control",
                        ));
                    }
                    for footprint in op.footprints {
                        self.buffer(footprint.buffer, footprint.access == Access::Write)?;
                        let storage = self
                            .program
                            .threadgroup_buffers
                            .iter()
                            .find(|b| b.name == footprint.buffer)
                            .map(|b| b.element)
                            .or_else(|| {
                                self.program
                                    .device_buffers
                                    .iter()
                                    .find(|b| b.name == footprint.buffer)
                                    .map(|b| ScalarType::storage(b.element))
                            });
                        if storage != Some(footprint.element) {
                            return Err(error(
                                "E_CHECK_COLLECTIVE",
                                format!(
                                    "{}: collective footprint storage type mismatch",
                                    footprint.buffer
                                ),
                            ));
                        }
                        if self.expr(footprint.offset, &env, 0)?.index()?.0 > allowed {
                            return Err(error(
                                "E_CHECK_COLLECTIVE",
                                "collective footprint offset is not uniform across its participants",
                            ));
                        }
                        if footprint.rows == 0
                            || footprint.columns == 0
                            || (footprint.clipping.is_none() && footprint.stride < footprint.columns)
                        {
                            return Err(error(
                                "E_CHECK_COLLECTIVE",
                                "empty or internally overlapping collective footprint",
                            ));
                        }
                    }
                }
                Ok(())
            })();
            result.map_err(|e| e.at(&site))?;
        }
        Ok(())
    }
}
