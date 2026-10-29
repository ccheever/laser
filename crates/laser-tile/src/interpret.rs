use crate::model::*;
use crate::numeric::{
    Q4Block, bf16_to_f32, canonical, f16_to_f32, f32_to_bf16, f32_to_f16, maximum,
};
use crate::validate::{Instance, origin};
use std::collections::BTreeMap;

/// Row-major host storage. F16 and BF16 carry raw IEEE encoding bits.
#[derive(Clone, Debug, PartialEq)]
pub enum Buffer {
    F32(Vec<f32>),
    F16(Vec<u16>),
    BF16(Vec<u16>),
    I32(Vec<i32>),
    U8(Vec<u8>),
    Q4B32(Vec<Q4Block>),
}

pub type Buffers = BTreeMap<String, Buffer>;

impl Buffer {
    pub fn zeros(element: ElementType, len: usize) -> Self {
        match element {
            ElementType::F32 => Self::F32(vec![0.0; len]),
            ElementType::F16 => Self::F16(vec![0; len]),
            ElementType::BF16 => Self::BF16(vec![0; len]),
            ElementType::I32 => Self::I32(vec![0; len]),
            ElementType::U8 => Self::U8(vec![0; len]),
            ElementType::Q4B32 => Self::Q4B32(vec![Q4Block::default(); len]),
        }
    }
    pub fn element(&self) -> ElementType {
        match self {
            Self::F32(_) => ElementType::F32,
            Self::F16(_) => ElementType::F16,
            Self::BF16(_) => ElementType::BF16,
            Self::I32(_) => ElementType::I32,
            Self::U8(_) => ElementType::U8,
            Self::Q4B32(_) => ElementType::Q4B32,
        }
    }
    pub fn len(&self) -> usize {
        match self {
            Self::F32(v) => v.len(),
            Self::F16(v) | Self::BF16(v) => v.len(),
            Self::I32(v) => v.len(),
            Self::U8(v) => v.len(),
            Self::Q4B32(v) => v.len(),
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn get(&self, index: usize) -> Scalar {
        match self {
            Self::F32(v) => Scalar::F32(v[index]),
            Self::F16(v) => Scalar::F16(v[index]),
            Self::BF16(v) => Scalar::BF16(v[index]),
            Self::I32(v) => Scalar::I32(v[index]),
            Self::U8(v) => Scalar::U8(v[index]),
            Self::Q4B32(v) => Scalar::Q4B32(v[index]),
        }
    }
    fn set(&mut self, index: usize, value: Scalar) {
        match (self, value) {
            (Self::F32(v), Scalar::F32(n)) => v[index] = n,
            (Self::F16(v), Scalar::F16(n)) | (Self::BF16(v), Scalar::BF16(n)) => v[index] = n,
            (Self::I32(v), Scalar::I32(n)) => v[index] = n,
            (Self::U8(v), Scalar::U8(n)) => v[index] = n,
            (Self::Q4B32(v), Scalar::Q4B32(n)) => v[index] = n,
            _ => unreachable!("validated storage type"),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Scalar {
    F32(f32),
    F16(u16),
    BF16(u16),
    I32(i32),
    U8(u8),
    Q4B32(Q4Block),
}

impl Scalar {
    fn float(self) -> f32 {
        match self {
            Self::F32(n) => n,
            Self::F16(n) => f16_to_f32(n),
            Self::BF16(n) => bf16_to_f32(n),
            Self::I32(n) => n as f32,
            Self::U8(n) => n as f32,
            Self::Q4B32(_) => unreachable!("packed block in arithmetic"),
        }
    }
    fn int(self) -> i32 {
        match self {
            Self::I32(n) => n,
            Self::U8(n) => i32::from(n),
            _ => self.float() as i32,
        }
    }
    fn from_float(n: f32, ty: ElementType) -> Self {
        match ty {
            ElementType::F32 => Self::F32(n),
            ElementType::F16 => Self::F16(f32_to_f16(n)),
            ElementType::BF16 => Self::BF16(f32_to_bf16(n)),
            ElementType::I32 => Self::I32(n as i32),
            ElementType::U8 => Self::U8(n as u8),
            ElementType::Q4B32 => unreachable!(),
        }
    }
    fn convert(self, to: ElementType) -> Self {
        // A same-type conversion is a bit-preserving identity, including NaNs.
        match (self, to) {
            (Self::F32(_), ElementType::F32)
            | (Self::F16(_), ElementType::F16)
            | (Self::BF16(_), ElementType::BF16)
            | (Self::I32(_), ElementType::I32)
            | (Self::U8(_), ElementType::U8) => self,
            (Self::I32(n), ElementType::U8) => Self::U8(n as u8),
            (Self::U8(n), ElementType::I32) => Self::I32(n as i32),
            _ => Self::from_float(self.float(), to),
        }
    }
    fn zero(ty: ElementType) -> Self {
        if ty == ElementType::Q4B32 {
            Self::Q4B32(Q4Block::default())
        } else {
            Self::from_float(0.0, ty)
        }
    }
}

pub(crate) fn literal(ty: ElementType, text: &str) -> Result<Scalar> {
    let error = || Diagnostic::new("E_LITERAL", format!("'{text}' is not a valid {ty} literal"));
    match ty {
        ElementType::I32 => Ok(Scalar::I32(text.parse().map_err(|_| error())?)),
        ElementType::U8 => Ok(Scalar::U8(text.parse().map_err(|_| error())?)),
        ElementType::Q4B32 => Err(error()),
        _ => Ok(Scalar::from_float(text.parse().map_err(|_| error())?, ty)),
    }
}

fn binary(op: Binary, a: Scalar, b: Scalar, ty: ElementType) -> Result<Scalar> {
    if ty.is_float() {
        let (a, b) = (a.float(), b.float());
        let n = match op {
            Binary::Add => a + b,
            Binary::Sub => a - b,
            Binary::Mul => a * b,
            Binary::Div => a / b,
            Binary::Max => maximum(a, b),
        };
        return Ok(Scalar::from_float(canonical(n), ty));
    }
    let (a, b) = (a.int(), b.int());
    let n = match op {
        Binary::Add => a.wrapping_add(b),
        Binary::Sub => a.wrapping_sub(b),
        Binary::Mul => a.wrapping_mul(b),
        Binary::Max => a.max(b),
        Binary::Div => {
            if b == 0 {
                return Err(Diagnostic::new(
                    "E_DIV_ZERO",
                    "integer tile division by zero",
                ));
            }
            a.wrapping_div(b)
        }
    };
    Ok(if ty == ElementType::U8 {
        Scalar::U8(n as u8)
    } else {
        Scalar::I32(n)
    })
}

#[derive(Clone)]
struct Tile {
    ty: TileType,
    data: Vec<Scalar>,
}
type Values = BTreeMap<String, Tile>;

/// Runs each output-tile program once, pid0-major then pid1-major. All storage
/// bindings are checked before execution; arithmetic errors are nontransactional.
pub fn interpret(instance: &Instance, buffers: &mut Buffers) -> Result<()> {
    for (name, ty) in instance.buffer_types() {
        let b = buffers
            .get(name)
            .ok_or_else(|| Diagnostic::new("E_BINDING", format!("missing host buffer '{name}'")))?;
        if b.element() != ty.element || b.len() != ty.shape[0] * ty.shape[1] {
            return Err(Diagnostic::new(
                "E_BINDING",
                format!(
                    "host buffer '{name}': expected {ty:?}, got {} elements of {}",
                    b.len(),
                    b.element()
                ),
            ));
        }
    }
    for name in buffers.keys() {
        if !instance.buffer_types().contains_key(name) {
            return Err(Diagnostic::new(
                "E_BINDING",
                format!("unexpected host buffer '{name}'"),
            ));
        }
    }
    let mut runner = Runner { instance, buffers };
    for row in 0..instance.grid()[0] {
        for col in 0..instance.grid()[1] {
            let mut indices =
                BTreeMap::from([("pid0".into(), row as i64), ("pid1".into(), col as i64)]);
            runner.block(&instance.kernel().body, &mut BTreeMap::new(), &mut indices)?;
        }
    }
    Ok(())
}

struct Runner<'a> {
    instance: &'a Instance,
    buffers: &'a mut Buffers,
}

fn linear(origin: [i64; 2], row: usize, col: usize, shape: [usize; 2]) -> Option<usize> {
    let r = origin[0] + row as i64;
    let c = origin[1] + col as i64;
    if r < 0 || c < 0 || r >= shape[0] as i64 || c >= shape[1] as i64 {
        None
    } else {
        Some(r as usize * shape[1] + c as usize)
    }
}

impl Runner<'_> {
    fn op(
        &self,
        op: &Op,
        ty: TileType,
        env: &Values,
        indices: &BTreeMap<String, i64>,
    ) -> Result<Tile> {
        let mut data = Vec::with_capacity(ty.shape[0] * ty.shape[1]);
        match op {
            Op::AttendDecode(a) => {
                data.extend(
                    attention_head(a, self.instance, self.buffers, indices["pid0"] as usize)?
                        .into_iter()
                        .map(Scalar::F32),
                );
            }
            Op::Splat {
                element,
                literal: text,
                ..
            } => {
                data.resize(ty.shape[0] * ty.shape[1], literal(*element, text)?);
            }
            Op::Load {
                buffer,
                origin: expr,
                padding,
                ..
            } => {
                let origin = origin(expr, self.instance.parameters(), indices)?;
                let shape = self.instance.buffer_types()[buffer].shape;
                let padding = padding
                    .as_ref()
                    .map(|text| literal(ty.element, text))
                    .transpose()?
                    .unwrap_or_else(|| Scalar::zero(ty.element));
                for r in 0..ty.shape[0] {
                    for c in 0..ty.shape[1] {
                        data.push(
                            linear(origin, r, c, shape)
                                .map(|i| self.buffers[buffer].get(i))
                                .unwrap_or(padding),
                        );
                    }
                }
            }
            Op::Binary { op, lhs, rhs } => {
                for (&a, &b) in env[lhs].data.iter().zip(&env[rhs].data) {
                    data.push(binary(*op, a, b, ty.element)?);
                }
            }
            Op::Convert { value, to } => {
                data.extend(env[value].data.iter().map(|n| n.convert(*to)));
            }
            Op::Reduce { op, value, axis } => {
                let input = &env[value];
                for r in 0..ty.shape[0] {
                    for c in 0..ty.shape[1] {
                        let mut acc = Scalar::zero(ty.element);
                        for k in 0..input.ty.shape[*axis] {
                            let i = if *axis == 0 {
                                k * input.ty.shape[1] + c
                            } else {
                                r * input.ty.shape[1] + k
                            };
                            acc = match op {
                                Reduction::Sum => {
                                    binary(Binary::Add, acc, input.data[i], ty.element)?
                                }
                                Reduction::Max if k == 0 => input.data[i],
                                Reduction::Max => {
                                    binary(Binary::Max, acc, input.data[i], ty.element)?
                                }
                            };
                        }
                        // Max of a singleton NaN must follow the same canonical rule.
                        if ty.element.is_float() {
                            acc = Scalar::from_float(canonical(acc.float()), ty.element);
                        }
                        data.push(acc);
                    }
                }
            }
            Op::Matmul { lhs, rhs, init, .. } => {
                let (a, b) = (&env[lhs], &env[rhs]);
                for r in 0..ty.shape[0] {
                    for c in 0..ty.shape[1] {
                        let mut acc = env[init].data[r * ty.shape[1] + c];
                        for k in 0..a.ty.shape[1] {
                            let av = a.data[r * a.ty.shape[1] + k].convert(ty.element);
                            let bv = b.data[k * b.ty.shape[1] + c].convert(ty.element);
                            let product = binary(Binary::Mul, av, bv, ty.element)?;
                            acc = binary(Binary::Add, acc, product, ty.element)?;
                        }
                        data.push(acc);
                    }
                }
            }
            Op::DequantQ4B32 { value } => {
                let input = &env[value];
                for r in 0..input.ty.shape[0] {
                    for c in 0..input.ty.shape[1] {
                        let Scalar::Q4B32(block) = input.data[r * input.ty.shape[1] + c] else {
                            unreachable!()
                        };
                        data.extend(block.dequantize().into_iter().map(Scalar::F32));
                    }
                }
            }
        }
        Ok(Tile { ty, data })
    }
    fn block(
        &mut self,
        body: &[Statement],
        env: &mut Values,
        indices: &mut BTreeMap<String, i64>,
    ) -> Result<()> {
        for stmt in body {
            match stmt {
                Statement::Let { name, op } => {
                    let tile = self.op(op, self.instance.value_types()[name], env, indices)?;
                    env.insert(name.clone(), tile);
                }
                Statement::Store {
                    buffer,
                    origin: expr,
                    value,
                    ..
                } => {
                    let tile = &env[value];
                    let origin = origin(expr, self.instance.parameters(), indices)?;
                    let shape = self.instance.buffer_types()[buffer].shape;
                    let dst = self.buffers.get_mut(buffer).unwrap();
                    for r in 0..tile.ty.shape[0] {
                        for c in 0..tile.ty.shape[1] {
                            if let Some(i) = linear(origin, r, c, shape) {
                                dst.set(i, tile.data[r * tile.ty.shape[1] + c]);
                            }
                        }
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
                    let mut states: Vec<Tile> =
                        carries.iter().map(|c| env[&c.initial].clone()).collect();
                    for k in self.instance.eval(start)?..self.instance.eval(end)? {
                        indices.insert(index.clone(), k);
                        let mut inner = env.clone();
                        for (c, state) in carries.iter().zip(&states) {
                            inner.insert(c.argument.clone(), state.clone());
                        }
                        self.block(body, &mut inner, indices)?;
                        states = yields.iter().map(|y| inner[y].clone()).collect();
                    }
                    indices.remove(index);
                    for (c, state) in carries.iter().zip(states) {
                        env.insert(c.result.clone(), state);
                    }
                }
            }
        }
        Ok(())
    }
}

// @ref LLP 0010#53-what-the-meaning-covers-and-floats — exact loop order from
// bench/tile/decode_reference.h: ascending-dimension FMA, full-context softmax,
// then ascending-token FMA of normalized weights. Splits do not affect meaning.
fn attention_head(
    a: &DecodeAttention,
    instance: &Instance,
    buffers: &Buffers,
    head: usize,
) -> Result<Vec<f32>> {
    let (len, _) = crate::attention::dimensions(a, instance.parameters())?;
    let (Buffer::F32(q), Buffer::F16(keys), Buffer::F16(vals)) =
        (&buffers[&a.query], &buffers[&a.kcache], &buffers[&a.vcache])
    else {
        unreachable!("validated attention bindings")
    };
    let mut scores = vec![0.0f32; len];
    let mut maxv = f32::NEG_INFINITY;
    for (token, score) in scores.iter_mut().enumerate() {
        let base = ((head / 4) * len + token) * 64;
        let mut sum = 0.0f32;
        for dim in 0..64 {
            sum = q[head * 64 + dim].mul_add(f16_to_f32(keys[base + dim]), sum);
        }
        *score = sum * 0.125;
        if !score.is_finite() {
            return Err(Diagnostic::new(
                "E_ATTENTION_NUMERIC",
                "attention requires finite scores",
            ));
        }
        maxv = maxv.max(*score);
    }
    let mut denom = 0.0f32;
    for score in &mut scores {
        *score = (*score - maxv).exp();
        denom += *score;
    }
    let mut output = vec![0.0f32; 64];
    for (dim, result) in output.iter_mut().enumerate() {
        let mut sum = 0.0f32;
        for (token, score) in scores.iter().enumerate() {
            let v = f16_to_f32(vals[((head / 4) * len + token) * 64 + dim]);
            if !v.is_finite() {
                return Err(Diagnostic::new(
                    "E_ATTENTION_NUMERIC",
                    "attention requires finite values",
                ));
            }
            sum = (score / denom).mul_add(v, sum);
        }
        *result = sum;
    }
    Ok(output)
}

/// Named decode graph operations share this interpreter boundary; ordered FMA
/// is explicit in their contract, separate from generic Matmul's mul/add.
pub(crate) fn interpret_layer_op(op: &crate::layer::Op, buffers: &mut Buffers) -> Result<()> {
    crate::layer_reference::interpret_op(op, buffers)
}
