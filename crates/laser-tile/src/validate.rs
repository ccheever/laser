use crate::model::*;
use crate::text::valid_name;
use std::collections::{BTreeMap, BTreeSet};

/// Only `instantiate` constructs this checked, immutable execution boundary.
#[derive(Clone, Debug)]
pub struct Instance {
    kernel: Kernel,
    parameters: Parameters,
    grid: [usize; 2],
    buffer_types: BTreeMap<String, TileType>,
    value_types: BTreeMap<String, TileType>,
}

impl Instance {
    pub fn kernel(&self) -> &Kernel {
        &self.kernel
    }
    pub fn parameters(&self) -> &Parameters {
        &self.parameters
    }
    pub fn grid(&self) -> [usize; 2] {
        self.grid
    }
    pub fn buffer_types(&self) -> &BTreeMap<String, TileType> {
        &self.buffer_types
    }
    pub fn value_types(&self) -> &BTreeMap<String, TileType> {
        &self.value_types
    }
    pub fn eval(&self, expr: &Expr) -> Result<i64> {
        constant(expr, &self.parameters)
    }
    pub fn shape(&self, expr: &ShapeExpr) -> Result<[usize; 2]> {
        shape(expr, &self.parameters)
    }
}

fn overflow() -> Diagnostic {
    Diagnostic::new("E_OVERFLOW", "compile-time index arithmetic exceeds i64")
}
fn add(a: i64, b: i64) -> Result<i64> {
    a.checked_add(b).ok_or_else(overflow)
}
fn mul(a: i64, b: i64) -> Result<i64> {
    a.checked_mul(b).ok_or_else(overflow)
}

pub(crate) fn constant(expr: &Expr, parameters: &Parameters) -> Result<i64> {
    let a = affine(expr, parameters, &BTreeMap::new())?;
    if !a.terms.is_empty() {
        return Err(Diagnostic::new(
            "E_CONSTANT",
            "expected compile-time expression",
        ));
    }
    Ok(a.offset)
}

fn shape(expr: &ShapeExpr, parameters: &Parameters) -> Result<[usize; 2]> {
    let mut out = [0; 2];
    for axis in 0..2 {
        let n = constant(&expr[axis], parameters)?;
        if n <= 0 {
            return Err(Diagnostic::new(
                "E_SHAPE",
                format!("axis {axis} extent must be positive, got {n}"),
            ));
        }
        out[axis] = usize::try_from(n).map_err(|_| overflow())?;
    }
    let count = out[0].checked_mul(out[1]).ok_or_else(overflow)?;
    if count > isize::MAX as usize {
        return Err(overflow());
    }
    Ok(out)
}

fn has_parameter(expr: &Expr) -> bool {
    match expr {
        Expr::Int(_) => false,
        Expr::Name(_) => true,
        Expr::Add(a, b) | Expr::Sub(a, b) | Expr::Mul(a, b) | Expr::CeilDiv(a, b) => {
            has_parameter(a) || has_parameter(b)
        }
    }
}

fn tile_shape(expr: &ShapeExpr, parameters: &Parameters) -> Result<[usize; 2]> {
    let s = shape(expr, parameters)?;
    for axis in 0..2 {
        if s[axis] != 1 && !has_parameter(&expr[axis]) {
            return Err(Diagnostic::new(
                "E_SCHEDULE",
                format!("tile axis {axis}: non-unit extent must use a named schedule parameter"),
            ));
        }
    }
    Ok(s)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Affine {
    pub offset: i64,
    pub terms: BTreeMap<String, i64>,
}

type Ranges = BTreeMap<String, (i64, i64)>;

impl Affine {
    fn plus(mut self, other: Self) -> Result<Self> {
        self.offset = add(self.offset, other.offset)?;
        for (name, coefficient) in other.terms {
            let n = add(self.terms.get(&name).copied().unwrap_or(0), coefficient)?;
            if n == 0 {
                self.terms.remove(&name);
            } else {
                self.terms.insert(name, n);
            }
        }
        Ok(self)
    }
    fn scaled(mut self, factor: i64) -> Result<Self> {
        self.offset = mul(self.offset, factor)?;
        for c in self.terms.values_mut() {
            *c = mul(*c, factor)?;
        }
        self.terms.retain(|_, c| *c != 0);
        Ok(self)
    }
    fn range(&self, ranges: &Ranges) -> Result<(i64, i64)> {
        let (mut lo, mut hi) = (self.offset, self.offset);
        for (name, c) in &self.terms {
            let (a, b) = ranges[name];
            let (a, b) = (mul(a, *c)?, mul(b, *c)?);
            lo = add(lo, a.min(b))?;
            hi = add(hi, a.max(b))?;
        }
        Ok((lo, hi))
    }
    pub(crate) fn eval(&self, indices: &BTreeMap<String, i64>) -> Result<i64> {
        let mut value = self.offset;
        for (name, c) in &self.terms {
            let index = indices
                .get(name)
                .ok_or_else(|| Diagnostic::new("E_INDEX", format!("missing index '{name}'")))?;
            value = add(value, mul(*c, *index)?)?;
        }
        Ok(value)
    }
}

fn affine(expr: &Expr, parameters: &Parameters, ranges: &Ranges) -> Result<Affine> {
    match expr {
        Expr::Int(n) => Ok(Affine {
            offset: *n,
            terms: BTreeMap::new(),
        }),
        Expr::Name(name) => {
            if let Some(n) = parameters.get(name) {
                return Ok(Affine {
                    offset: *n,
                    terms: BTreeMap::new(),
                });
            }
            if !ranges.contains_key(name) {
                return Err(Diagnostic::new(
                    "E_NAME",
                    format!("unknown index or parameter '{name}'"),
                ));
            }
            Ok(Affine {
                offset: 0,
                terms: BTreeMap::from([(name.clone(), 1)]),
            })
        }
        Expr::Add(a, b) => affine(a, parameters, ranges)?.plus(affine(b, parameters, ranges)?),
        Expr::Sub(a, b) => {
            affine(a, parameters, ranges)?.plus(affine(b, parameters, ranges)?.scaled(-1)?)
        }
        Expr::Mul(a, b) => {
            let a = affine(a, parameters, ranges)?;
            let b = affine(b, parameters, ranges)?;
            if a.terms.is_empty() {
                b.scaled(a.offset)
            } else if b.terms.is_empty() {
                a.scaled(b.offset)
            } else {
                Err(Diagnostic::new(
                    "E_AFFINE",
                    "index multiplication requires a compile-time constant operand",
                ))
            }
        }
        Expr::CeilDiv(a, b) => {
            let a = affine(a, parameters, ranges)?;
            let b = affine(b, parameters, ranges)?;
            if !a.terms.is_empty() || !b.terms.is_empty() || a.offset < 0 || b.offset <= 0 {
                return Err(Diagnostic::new(
                    "E_CONSTANT",
                    "ceildiv requires compile-time numerator >= 0 and denominator > 0",
                ));
            }
            Ok(Affine {
                offset: a.offset / b.offset + i64::from(a.offset % b.offset != 0),
                terms: BTreeMap::new(),
            })
        }
    }
}

/// Normalize an origin from an already checked Instance. Keep the same term
/// order that the validator used for its checked range arithmetic: printing
/// the original tree could reintroduce overflowing cancelled subexpressions.
pub(crate) fn lowering_affine(expr: &Expr, parameters: &Parameters) -> Result<Affine> {
    fn indices(expr: &Expr, parameters: &Parameters, ranges: &mut Ranges) {
        match expr {
            Expr::Name(name) if !parameters.contains_key(name) => {
                ranges.insert(name.clone(), (0, 0));
            }
            Expr::Add(a, b) | Expr::Sub(a, b) | Expr::Mul(a, b) | Expr::CeilDiv(a, b) => {
                indices(a, parameters, ranges);
                indices(b, parameters, ranges);
            }
            _ => (),
        }
    }
    let mut ranges = Ranges::new();
    indices(expr, parameters, &mut ranges);
    affine(expr, parameters, &ranges)
}

/// Evaluate an already validated affine origin at a particular program/loop id.
pub(crate) fn origin(
    expr: &ShapeExpr,
    parameters: &Parameters,
    indices: &BTreeMap<String, i64>,
) -> Result<[i64; 2]> {
    let ranges = indices
        .iter()
        .map(|(name, n)| (name.clone(), (*n, *n)))
        .collect();
    Ok([
        affine(&expr[0], parameters, &ranges)?.eval(indices)?,
        affine(&expr[1], parameters, &ranges)?.eval(indices)?,
    ])
}

// @ref LLP 0010#574-if-the-tile-compiler-is-built — grid and stores must share
// the same output layout; an arbitrary affine store is not sufficient evidence.
pub fn instantiate(kernel: &Kernel, parameters: &Parameters) -> Result<Instance> {
    if !valid_name(&kernel.name) {
        return Err(Diagnostic::new("E_NAME", "invalid kernel identifier"));
    }
    let mut v = Validator {
        kernel,
        parameters,
        grid: [0; 2],
        buffers: BTreeMap::new(),
        values: BTreeMap::new(),
        names: BTreeSet::from(["pid0".into(), "pid1".into()]),
        stores: BTreeSet::new(),
    };
    for name in &kernel.parameters {
        v.fresh(name)?;
        if parameters.get(name).is_none_or(|n| *n <= 0) {
            return Err(Diagnostic::new(
                "E_PARAMETER",
                format!("parameter '{name}' must be supplied and positive"),
            ));
        }
    }
    for name in parameters.keys() {
        if !kernel.parameters.contains(name) {
            return Err(Diagnostic::new(
                "E_PARAMETER",
                format!("unexpected parameter '{name}'"),
            ));
        }
    }
    v.grid = shape(&kernel.grid, parameters)?;
    let mut outputs = 0;
    for b in &kernel.buffers {
        v.fresh(&b.name)?;
        let ty = TileType {
            element: b.element,
            shape: shape(&b.shape, parameters)?,
        };
        v.buffers.insert(b.name.clone(), ty);
        match (b.access, &b.tile) {
            (Access::Read, None) => (),
            (Access::Write, Some(tile)) => {
                outputs += 1;
                let tile = tile_shape(tile, parameters)?;
                let expected = [ty.shape[0].div_ceil(tile[0]), ty.shape[1].div_ceil(tile[1])];
                if v.grid != expected {
                    return Err(Diagnostic::new(
                        "E_GRID",
                        format!(
                            "output '{}' requires grid {expected:?}, got {:?}",
                            b.name, v.grid
                        ),
                    ));
                }
            }
            _ => {
                return Err(Diagnostic::new(
                    "E_LAYOUT",
                    format!(
                        "buffer '{}': exactly write buffers must declare an ownership tile",
                        b.name
                    ),
                ));
            }
        }
    }
    if outputs == 0 {
        return Err(Diagnostic::new("E_GRID", "kernel requires a write buffer"));
    }
    let mut ranges = BTreeMap::from([
        ("pid0".into(), (0, v.grid[0] as i64 - 1)),
        ("pid1".into(), (0, v.grid[1] as i64 - 1)),
    ]);
    v.block(&kernel.body, &mut BTreeMap::new(), &mut ranges, false)?;
    for b in &kernel.buffers {
        if b.access == Access::Write && !v.stores.contains(&b.name) {
            return Err(Diagnostic::new(
                "E_STORE",
                format!("output '{}' has no store", b.name),
            ));
        }
    }
    Ok(Instance {
        kernel: kernel.clone(),
        parameters: parameters.clone(),
        grid: v.grid,
        buffer_types: v.buffers,
        value_types: v.values,
    })
}

struct Validator<'a> {
    kernel: &'a Kernel,
    parameters: &'a Parameters,
    grid: [usize; 2],
    buffers: BTreeMap<String, TileType>,
    values: BTreeMap<String, TileType>,
    names: BTreeSet<String>,
    stores: BTreeSet<String>,
}

type Values = BTreeMap<String, TileType>;

fn value(env: &Values, name: &str) -> Result<TileType> {
    env.get(name)
        .copied()
        .ok_or_else(|| Diagnostic::new("E_VALUE", format!("tile '{name}' is not in scope")))
}
fn same(actual: TileType, expected: TileType, context: &str) -> Result<()> {
    if actual != expected {
        return Err(Diagnostic::new(
            "E_TYPE",
            format!("{context}: expected {expected:?}, got {actual:?}"),
        ));
    }
    Ok(())
}

impl Validator<'_> {
    fn fresh(&mut self, name: &str) -> Result<()> {
        if !valid_name(name) || !self.names.insert(name.into()) {
            return Err(Diagnostic::new(
                "E_NAME",
                format!("invalid or duplicate identifier '{name}'"),
            ));
        }
        Ok(())
    }
    fn bind(&mut self, env: &mut Values, name: &str, ty: TileType) -> Result<()> {
        self.fresh(name)?;
        env.insert(name.into(), ty);
        self.values.insert(name.into(), ty);
        Ok(())
    }
    fn buffer(&self, name: &str, access: Access) -> Result<&BufferParam> {
        let b = self
            .kernel
            .buffers
            .iter()
            .find(|b| b.name == name)
            .ok_or_else(|| Diagnostic::new("E_BUFFER", format!("unknown buffer '{name}'")))?;
        if b.access != access {
            return Err(Diagnostic::new(
                "E_ACCESS",
                format!("buffer '{name}' does not permit {access:?} access"),
            ));
        }
        Ok(b)
    }
    fn bounds(
        &self,
        name: &str,
        origin: &ShapeExpr,
        tile: [usize; 2],
        masked: bool,
        ranges: &Ranges,
    ) -> Result<()> {
        let extent = self.buffers[name].shape;
        for axis in 0..2 {
            let index = affine(&origin[axis], self.parameters, ranges)?;
            let (lo, hi) = index.range(ranges)?;
            let hi = add(hi, tile[axis] as i64 - 1)?;
            if !masked && (lo < 0 || hi >= extent[axis] as i64) {
                return Err(Diagnostic::new(
                    "E_BOUNDS",
                    format!(
                        "buffer '{name}' axis {axis}: access spans {lo}..={hi}, extent {}; edge requires masked access",
                        extent[axis]
                    ),
                ));
            }
        }
        Ok(())
    }
    fn op(&self, op: &Op, env: &Values, ranges: &Ranges) -> Result<TileType> {
        match op {
            Op::AttendDecode(a) => crate::attention::validate_op(
                a,
                self.kernel,
                self.parameters,
                &self.buffers,
                self.grid,
            ),
            Op::Splat {
                element,
                shape: s,
                literal,
            } => {
                crate::interpret::literal(*element, literal)?;
                Ok(TileType {
                    element: *element,
                    shape: tile_shape(s, self.parameters)?,
                })
            }
            Op::Load {
                buffer,
                origin,
                shape: s,
                masked,
                padding,
            } => {
                let b = self.buffer(buffer, Access::Read)?;
                if let Some(text) = padding {
                    if !masked {
                        return Err(Diagnostic::new(
                            "E_MASK",
                            "explicit padding requires a masked load",
                        ));
                    }
                    crate::interpret::literal(b.element, text)?;
                }
                let s = tile_shape(s, self.parameters)?;
                self.bounds(buffer, origin, s, *masked, ranges)?;
                Ok(TileType {
                    element: b.element,
                    shape: s,
                })
            }
            Op::Binary { lhs, rhs, .. } => {
                let a = value(env, lhs)?;
                same(value(env, rhs)?, a, "elementwise operands")?;
                if a.element == ElementType::Q4B32 {
                    return Err(Diagnostic::new(
                        "E_TYPE",
                        "packed blocks require dequant_q4b32 before arithmetic",
                    ));
                }
                Ok(a)
            }
            Op::Convert { value: input, to } => {
                let a = value(env, input)?;
                if a.element == ElementType::Q4B32 || *to == ElementType::Q4B32 {
                    return Err(Diagnostic::new(
                        "E_TYPE",
                        "convert cannot pack or unpack q4b32",
                    ));
                }
                Ok(TileType { element: *to, ..a })
            }
            Op::Reduce {
                value: input, axis, ..
            } => {
                let mut a = value(env, input)?;
                if *axis > 1 || a.element == ElementType::Q4B32 {
                    return Err(Diagnostic::new(
                        "E_TYPE",
                        "reduce requires numeric tiles and axis 0 or 1",
                    ));
                }
                a.shape[*axis] = 1;
                Ok(a)
            }
            Op::Matmul {
                lhs,
                rhs,
                init,
                accumulator,
            } => {
                let a = value(env, lhs)?;
                let b = value(env, rhs)?;
                let compatible = if a.element.is_float() && b.element.is_float() {
                    *accumulator == ElementType::F32
                } else {
                    matches!(a.element, ElementType::I32 | ElementType::U8)
                        && matches!(b.element, ElementType::I32 | ElementType::U8)
                        && *accumulator == ElementType::I32
                };
                if !compatible || a.shape[1] != b.shape[0] {
                    return Err(Diagnostic::new(
                        "E_TYPE",
                        format!(
                            "matmul operands {a:?}, {b:?} incompatible with {accumulator} accumulator"
                        ),
                    ));
                }
                let out = TileType {
                    element: *accumulator,
                    shape: [a.shape[0], b.shape[1]],
                };
                same(value(env, init)?, out, "matmul initial accumulator")?;
                Ok(out)
            }
            Op::DequantQ4B32 { value: input } => {
                let a = value(env, input)?;
                if a.element != ElementType::Q4B32 {
                    return Err(Diagnostic::new(
                        "E_TYPE",
                        "dequant_q4b32 requires q4b32 input",
                    ));
                }
                let cols = a.shape[1].checked_mul(32).ok_or_else(overflow)?;
                if a.shape[0]
                    .checked_mul(cols)
                    .is_none_or(|n| n > isize::MAX as usize)
                {
                    return Err(overflow());
                }
                Ok(TileType {
                    element: ElementType::F32,
                    shape: [a.shape[0], cols],
                })
            }
        }
    }
    fn block(
        &mut self,
        body: &[Statement],
        env: &mut Values,
        ranges: &mut Ranges,
        in_loop: bool,
    ) -> Result<()> {
        for stmt in body {
            match stmt {
                Statement::Let { name, op } => {
                    let ty = self.op(op, env, ranges)?;
                    self.bind(env, name, ty)?;
                }
                Statement::Store {
                    buffer,
                    origin,
                    value: input,
                    masked,
                } => {
                    let b = self.buffer(buffer, Access::Write)?;
                    let tile = shape(b.tile.as_ref().unwrap(), self.parameters)?;
                    let ty = TileType {
                        element: b.element,
                        shape: tile,
                    };
                    same(value(env, input)?, ty, &format!("store '{buffer}'"))?;
                    for axis in 0..2 {
                        let a = affine(&origin[axis], self.parameters, ranges)?;
                        let expected = Affine {
                            offset: 0,
                            terms: BTreeMap::from([(format!("pid{axis}"), tile[axis] as i64)]),
                        };
                        if a != expected {
                            return Err(Diagnostic::new(
                                "E_STORE_OWNERSHIP",
                                format!(
                                    "store '{buffer}' axis {axis}: expected origin pid{axis} * {} (+ implicit local index), got {a:?}",
                                    tile[axis]
                                ),
                            ));
                        }
                    }
                    self.bounds(buffer, origin, tile, *masked, ranges)?;
                    if in_loop || !self.stores.insert(buffer.clone()) {
                        return Err(Diagnostic::new(
                            "E_STORE",
                            format!("output '{buffer}' requires exactly one top-level store"),
                        ));
                    }
                }
                Statement::For {
                    index,
                    start,
                    end,
                    carries,
                    body,
                    yields,
                } => {
                    let start = constant(start, self.parameters)?;
                    let end = constant(end, self.parameters)?;
                    if start < 0 || end < start {
                        return Err(Diagnostic::new("E_LOOP", "loop requires 0 <= start <= end"));
                    }
                    if carries.len() != yields.len() {
                        return Err(Diagnostic::new(
                            "E_LOOP",
                            "loop carry and yield counts differ",
                        ));
                    }
                    self.fresh(index)?;
                    let mut inner = env.clone();
                    let mut inner_ranges = ranges.clone();
                    // Empty loops still typecheck; this conservative singleton is never executed.
                    inner_ranges.insert(index.clone(), (start, (end - 1).max(start)));
                    let mut types = Vec::new();
                    for c in carries {
                        let ty = value(env, &c.initial)?;
                        types.push(ty);
                        self.bind(&mut inner, &c.argument, ty)?;
                    }
                    self.block(body, &mut inner, &mut inner_ranges, true)?;
                    for ((c, y), ty) in carries.iter().zip(yields).zip(types) {
                        same(value(&inner, y)?, ty, &format!("loop yield '{y}'"))?;
                        self.bind(env, &c.result, ty)?;
                    }
                }
            }
        }
        Ok(())
    }
}
