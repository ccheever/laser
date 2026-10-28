use crate::interpret::{Scalar, literal};
use crate::lowered::{Expression as X, IndexOp as I, Instruction as S, *};
use crate::*;

fn value(name: &str) -> String {
    format!("v_{name}")
}
fn device(name: &str) -> String {
    format!("d_{name}")
}
fn loop_name(name: &str) -> String {
    format!("u_{name}")
}
fn n(n: usize) -> X {
    X::int(n)
}
fn add(a: X, b: X) -> X {
    a.index(I::Add, b)
}
fn mul(a: X, b: X) -> X {
    a.index(I::Mul, b)
}
fn div(a: X, b: X) -> X {
    a.index(I::Div, b)
}
fn rem(a: X, b: X) -> X {
    a.index(I::Rem, b)
}
fn load(name: &str, index: X) -> X {
    X::load(&value(name), index)
}
fn store(buffer: &str, index: X, value: X) -> S {
    S::Store {
        buffer: buffer.into(),
        index,
        value,
    }
}

fn literal_expression(element: ElementType, text: &str) -> Result<X> {
    Ok(match literal(element, text)? {
        Scalar::F32(x) => X::F32Bits(x.to_bits()),
        Scalar::F16(x) | Scalar::BF16(x) => X::Int(i64::from(x)),
        Scalar::I32(x) => X::Int(i64::from(x)),
        Scalar::U8(x) => X::Int(i64::from(x)),
        Scalar::Q4B32(_) => unreachable!(),
    })
}

// @ref LLP 0010#574-if-the-tile-compiler-is-built — the final representation
// exposes every memory operation and barrier; lowering remains trusted for math.
pub fn lower(instance: &Instance, options: LoweringOptions) -> Result<ThreadgroupProgram> {
    if let Some(program) = crate::gemv::try_lower(instance, options, Default::default())? {
        return Ok(program);
    }
    if options.threads_per_threadgroup == 0 || options.threads_per_threadgroup > 1024 {
        return Err(Diagnostic::new(
            "E_SCHEDULE",
            "threads_per_threadgroup must be in 1..=1024",
        ));
    }
    let mut l = Lowerer {
        instance,
        next: 0,
        program: ThreadgroupProgram {
            entry: format!("tile_{}", instance.kernel().name),
            grid: instance.grid(),
            options,
            device_buffers: instance
                .kernel()
                .buffers
                .iter()
                .map(|b| {
                    Ok(DeviceBuffer {
                        name: device(&b.name),
                        binding: b.name.clone(),
                        element: b.element,
                        shape: instance.buffer_types()[&b.name].shape,
                        access: b.access,
                        output_tile: b.tile.as_ref().map(|t| instance.shape(t)).transpose()?,
                    })
                })
                .collect::<Result<_>>()?,
            threadgroup_buffers: Vec::new(),
            body: Vec::new(),
        },
    };
    for b in &l.program.device_buffers {
        let width = if b.element == ElementType::Q4B32 {
            18
        } else {
            ScalarType::storage(b.element).bytes()
        };
        if b.shape[0]
            .checked_mul(b.shape[1])
            .and_then(|len| len.checked_mul(width))
            .is_none_or(|bytes| bytes > isize::MAX as usize)
        {
            return Err(Diagnostic::new(
                "E_RESOURCE",
                format!(
                    "buffer '{}' byte length exceeds addressable storage",
                    b.binding
                ),
            ));
        }
    }
    if options.matmul == MatmulLowering::Mpp
        && let Some(body) = crate::mpp::direct(instance, options)?
    {
        l.program.body = body;
        return Ok(l.program);
    }
    for (name, ty) in instance.value_types() {
        let len = ty.shape[0]
            .checked_mul(ty.shape[1])
            .and_then(|v| {
                v.checked_mul(if ty.element == ElementType::Q4B32 {
                    18
                } else {
                    1
                })
            })
            .ok_or_else(|| Diagnostic::new("E_RESOURCE", "threadgroup allocation overflow"))?;
        l.allocate(value(name), ScalarType::storage(ty.element), len)?;
    }
    l.program.body = l.block(&instance.kernel().body)?;
    Ok(l.program)
}

struct Lowerer<'a> {
    instance: &'a Instance,
    program: ThreadgroupProgram,
    next: usize,
}

impl Lowerer<'_> {
    fn allocate(&mut self, name: String, element: ScalarType, len: usize) -> Result<()> {
        // Conservative cap on the raw total. The host also checks Metal's actual
        // aligned static allocation against the queried device limit.
        if len
            .checked_mul(element.bytes())
            .and_then(|b| b.checked_add(self.program.threadgroup_bytes()))
            .is_none_or(|b| b > 32768)
        {
            return Err(Diagnostic::new(
                "E_RESOURCE",
                "schedule exceeds 32 KiB of threadgroup storage; use smaller tiles",
            ));
        }
        self.program
            .threadgroup_buffers
            .push(ThreadgroupBuffer { name, element, len });
        Ok(())
    }
    fn fresh(&mut self, prefix: &str) -> String {
        let name = format!("l_{prefix}_{}", self.next);
        self.next += 1;
        name
    }
    fn ty(&self, name: &str) -> TileType {
        self.instance.value_types()[name]
    }
    fn expr(&self, expr: &Expr) -> Result<X> {
        let affine = crate::validate::lowering_affine(expr, self.instance.parameters())?;
        let mut result = X::Int(affine.offset);
        for (name, coefficient) in affine.terms {
            let index = match name.as_str() {
                "pid0" => X::Builtin(Builtin::ProgramId(0)),
                "pid1" => X::Builtin(Builtin::ProgramId(1)),
                _ => X::var(&loop_name(&name)),
            };
            result = add(result, mul(X::Int(coefficient), index));
        }
        Ok(result)
    }
    fn parallel(
        &mut self,
        len: usize,
        f: impl FnOnce(&mut Self, X) -> Result<Vec<S>>,
    ) -> Result<Vec<S>> {
        let round = self.fresh("round");
        let index = self.fresh("i");
        let body = f(self, X::var(&index))?;
        let threads = self.program.options.threads_per_threadgroup;
        Ok(vec![
            S::For {
                index: round.clone(),
                start: n(0),
                end: n(len.div_ceil(threads)),
                step: n(1),
                body: vec![
                    S::Let {
                        name: index.clone(),
                        ty: ScalarType::Index,
                        value: add(
                            mul(X::var(&round), n(threads)),
                            X::Builtin(Builtin::ThreadIndex),
                        ),
                    },
                    S::If {
                        condition: X::var(&index).index(I::Less, n(len)),
                        then_body: body,
                        else_body: vec![],
                    },
                ],
            },
            S::Barrier,
        ])
    }
    fn copy(&mut self, dst: &str, src: &str) -> Result<Vec<S>> {
        let ty = self.ty(src);
        let len = ty.shape[0]
            * ty.shape[1]
            * if ty.element == ElementType::Q4B32 {
                18
            } else {
                1
            };
        self.parallel(len, |_, i| {
            Ok(vec![store(&value(dst), i.clone(), load(src, i))])
        })
    }
    fn block(&mut self, body: &[Statement]) -> Result<Vec<S>> {
        let mut out = Vec::new();
        for stmt in body {
            match stmt {
                Statement::Let { name, op } => out.extend(self.op(name, op)?),
                Statement::Store {
                    buffer,
                    origin,
                    value: src,
                    masked,
                } => {
                    let ty = self.ty(src);
                    let shape = self.instance.buffer_types()[buffer].shape;
                    let bytes = if ty.element == ElementType::Q4B32 {
                        18
                    } else {
                        1
                    };
                    out.extend(self.parallel(ty.shape[0] * ty.shape[1] * bytes, |l, i| {
                        let (idx, mask) = l.access(origin, shape, ty.shape, i.clone(), bytes)?;
                        let s = store(&device(buffer), idx, load(src, i));
                        Ok(if *masked {
                            vec![S::If {
                                condition: mask,
                                then_body: vec![s],
                                else_body: vec![],
                            }]
                        } else {
                            vec![s]
                        })
                    })?);
                }
                Statement::For {
                    index,
                    start,
                    end,
                    carries,
                    body,
                    yields,
                } => {
                    for c in carries {
                        out.extend(self.copy(&c.result, &c.initial)?);
                    }
                    let mut inner = Vec::new();
                    for c in carries {
                        inner.extend(self.copy(&c.argument, &c.result)?);
                    }
                    inner.extend(self.block(body)?);
                    // Results are distinct from every argument and yield, so
                    // these copies implement simultaneous carry assignment.
                    for (c, y) in carries.iter().zip(yields) {
                        inner.extend(self.copy(&c.result, y)?);
                    }
                    out.push(S::For {
                        index: loop_name(index),
                        start: self.expr(start)?,
                        end: self.expr(end)?,
                        step: n(1),
                        body: inner,
                    });
                }
            }
        }
        Ok(out)
    }
    fn access(
        &self,
        origin: &ShapeExpr,
        buffer: [usize; 2],
        tile: [usize; 2],
        i: X,
        bytes: usize,
    ) -> Result<(X, X)> {
        let item = div(i.clone(), n(bytes));
        let r = add(self.expr(&origin[0])?, div(item.clone(), n(tile[1])));
        let c = add(self.expr(&origin[1])?, rem(item, n(tile[1])));
        let mask = r
            .clone()
            .index(I::GreaterEqual, n(0))
            .index(I::And, r.clone().index(I::Less, n(buffer[0])))
            .index(I::And, c.clone().index(I::GreaterEqual, n(0)))
            .index(I::And, c.clone().index(I::Less, n(buffer[1])));
        Ok((
            add(
                mul(add(mul(r, n(buffer[1])), c), n(bytes)),
                rem(i, n(bytes)),
            ),
            mask,
        ))
    }
    fn op(&mut self, name: &str, op: &Op) -> Result<Vec<S>> {
        let ty = self.ty(name);
        let len = ty.shape[0] * ty.shape[1];
        match op {
            Op::AttendDecode(_) => {
                return Err(Diagnostic::new(
                    "E_MULTI_DISPATCH",
                    "attend_decode requires attention::lower and its two-dispatch host plan",
                ));
            }
            Op::Splat {
                element, literal, ..
            } => {
                let x = literal_expression(*element, literal)?;
                self.parallel(len, |_, i| Ok(vec![store(&value(name), i, x)]))
            }
            Op::Load {
                buffer,
                origin,
                masked,
                padding,
                ..
            } => {
                let shape = self.instance.buffer_types()[buffer].shape;
                let bytes = if ty.element == ElementType::Q4B32 {
                    18
                } else {
                    1
                };
                let pad = if bytes == 18 {
                    n(0)
                } else {
                    literal_expression(ty.element, padding.as_deref().unwrap_or("0"))?
                };
                self.parallel(len * bytes, |l, i| {
                    let (idx, mask) = l.access(origin, shape, ty.shape, i.clone(), bytes)?;
                    let read = X::load(&device(buffer), idx);
                    let x = if *masked {
                        X::Select {
                            condition: Box::new(mask),
                            yes: Box::new(read),
                            no: Box::new(pad),
                        }
                    } else {
                        read
                    };
                    Ok(vec![store(&value(name), i, x)])
                })
            }
            Op::Binary { op, lhs, rhs } => {
                if *op == Binary::Div && !ty.element.is_float() {
                    return Err(Diagnostic::new(
                        "E_UNSUPPORTED",
                        "device integer division needs a checked runtime error channel",
                    ));
                }
                self.parallel(len, |_, i| {
                    Ok(vec![store(
                        &value(name),
                        i.clone(),
                        load(lhs, i.clone()).arithmetic(*op, ty.element, load(rhs, i)),
                    )])
                })
            }
            Op::Convert { value: src, to } => {
                let from = self.ty(src).element;
                self.parallel(len, |_, i| {
                    Ok(vec![store(
                        &value(name),
                        i.clone(),
                        load(src, i).convert(from, *to),
                    )])
                })
            }
            Op::Reduce {
                op,
                value: src,
                axis,
            } => {
                let a = self.ty(src);
                self.parallel(len, |l, i| {
                    let r = div(i.clone(), n(ty.shape[1]));
                    let c = rem(i.clone(), n(ty.shape[1]));
                    let offset = if *axis == 0 { c } else { mul(r, n(a.shape[1])) };
                    let stride = if *axis == 0 { a.shape[1] } else { 1 };
                    let acc = l.fresh("acc");
                    let k = l.fresh("k");
                    let max = *op == Reduction::Max;
                    let init = if max {
                        load(src, offset.clone()).arithmetic(
                            Binary::Max,
                            ty.element,
                            load(src, offset.clone()),
                        )
                    } else {
                        literal_expression(ty.element, "0")?
                    };
                    Ok(vec![
                        S::Let {
                            name: acc.clone(),
                            ty: ScalarType::storage(ty.element),
                            value: init,
                        },
                        S::For {
                            index: k.clone(),
                            start: n(usize::from(max)),
                            end: n(a.shape[*axis]),
                            step: n(1),
                            body: vec![S::Assign {
                                name: acc.clone(),
                                value: X::var(&acc).arithmetic(
                                    if max { Binary::Max } else { Binary::Add },
                                    ty.element,
                                    load(src, add(offset, mul(X::var(&k), n(stride)))),
                                ),
                            }],
                        },
                        store(&value(name), i, X::var(&acc)),
                    ])
                })
            }
            Op::Matmul { lhs, rhs, init, .. } => {
                if self
                    .program
                    .options
                    .matmul_uses_matrices(self.ty(lhs), self.ty(rhs))
                {
                    if self.program.options.matmul == MatmulLowering::Mpp {
                        return Ok(vec![
                            crate::mpp::staged(self.instance, name, lhs, rhs, init),
                            S::Barrier,
                        ]);
                    }
                    self.matrix(name, lhs, rhs, init)
                } else {
                    self.scalar_matrix(name, lhs, rhs, init)
                }
            }
            Op::DequantQ4B32 { value: src } => self.parallel(len, |_, i| {
                let row = div(i.clone(), n(ty.shape[1]));
                let col = rem(i.clone(), n(ty.shape[1]));
                let block = mul(
                    add(mul(row, n(ty.shape[1] / 32)), div(col.clone(), n(32))),
                    n(18),
                );
                let bits = load(src, block.clone()).cast(ScalarType::U32).index(
                    I::BitOr,
                    load(src, add(block.clone(), n(1)))
                        .cast(ScalarType::U32)
                        .index(I::ShiftLeft, n(8)),
                );
                let d = bits
                    .cast(ScalarType::U16)
                    .convert(ElementType::F16, ElementType::F32);
                let byte =
                    load(src, add(add(block, n(2)), rem(col.clone(), n(16)))).cast(ScalarType::I32);
                let q = X::Select {
                    condition: Box::new(rem(col, n(32)).index(I::Less, n(16))),
                    yes: Box::new(byte.clone().index(I::BitAnd, n(15))),
                    no: Box::new(byte.index(I::ShiftRight, n(4))),
                };
                let q = q.index(I::Sub, n(8)).cast(ScalarType::F32);
                Ok(vec![store(
                    &value(name),
                    i,
                    d.arithmetic(Binary::Mul, ElementType::F32, q),
                )])
            }),
        }
    }
    fn scalar_matrix(&mut self, name: &str, lhs: &str, rhs: &str, init: &str) -> Result<Vec<S>> {
        let ty = self.ty(name);
        let a = self.ty(lhs);
        let b = self.ty(rhs);
        self.parallel(ty.shape[0] * ty.shape[1], |l, i| {
            let acc = l.fresh("acc");
            let k = l.fresh("k");
            let av = load(
                lhs,
                add(
                    mul(div(i.clone(), n(ty.shape[1])), n(a.shape[1])),
                    X::var(&k),
                ),
            )
            .convert(a.element, ty.element);
            let bv = load(
                rhs,
                add(
                    mul(X::var(&k), n(b.shape[1])),
                    rem(i.clone(), n(ty.shape[1])),
                ),
            )
            .convert(b.element, ty.element);
            Ok(vec![
                S::Let {
                    name: acc.clone(),
                    ty: ScalarType::storage(ty.element),
                    value: load(init, i.clone()),
                },
                S::For {
                    index: k,
                    start: n(0),
                    end: n(a.shape[1]),
                    step: n(1),
                    body: vec![S::Assign {
                        name: acc.clone(),
                        value: X::var(&acc).arithmetic(
                            Binary::Add,
                            ty.element,
                            av.arithmetic(Binary::Mul, ty.element, bv),
                        ),
                    }],
                },
                store(&value(name), i, X::var(&acc)),
            ])
        })
    }
    fn matrix_operand(&mut self, name: &str) -> Result<(String, MatrixElement, Vec<S>)> {
        let ty = self.ty(name);
        if ty.element != ElementType::BF16 {
            return Ok((
                value(name),
                if ty.element == ElementType::F16 {
                    MatrixElement::F16
                } else {
                    MatrixElement::F32
                },
                vec![],
            ));
        }
        let scratch = self.fresh("bf16");
        let len = ty.shape[0] * ty.shape[1];
        self.allocate(scratch.clone(), ScalarType::F32, len)?;
        let body = self.parallel(len, |_, i| {
            Ok(vec![store(
                &scratch,
                i.clone(),
                load(name, i).convert(ElementType::BF16, ElementType::F32),
            )])
        })?;
        Ok((scratch, MatrixElement::F32, body))
    }
    fn matrix(&mut self, name: &str, lhs: &str, rhs: &str, init: &str) -> Result<Vec<S>> {
        let a = self.ty(lhs);
        let b = self.ty(rhs);
        let (ab, ae, mut out) = self.matrix_operand(lhs)?;
        let (bb, be, setup) = self.matrix_operand(rhs)?;
        out.extend(setup);
        let fragment = self.fresh("fragment");
        let round = self.fresh("matrix_round");
        let fragments = (a.shape[0] / 8) * (b.shape[1] / 8);
        let groups = self.program.options.threads_per_threadgroup / 32;
        let k = self.fresh("k8");
        let ma = self.fresh("ma");
        let mb = self.fresh("mb");
        let mc = self.fresh("mc");
        let row = mul(div(X::var(&fragment), n(b.shape[1] / 8)), n(8));
        let col = mul(rem(X::var(&fragment), n(b.shape[1] / 8)), n(8));
        let co = add(mul(row.clone(), n(b.shape[1])), col.clone());
        let body = vec![
            S::MatrixDeclare {
                name: ma.clone(),
                element: ae,
            },
            S::MatrixDeclare {
                name: mb.clone(),
                element: be,
            },
            S::MatrixDeclare {
                name: mc.clone(),
                element: MatrixElement::F32,
            },
            S::MatrixLoad {
                matrix: mc.clone(),
                buffer: value(init),
                offset: co.clone(),
                stride: b.shape[1],
                element: MatrixElement::F32,
            },
            S::For {
                index: k.clone(),
                start: n(0),
                end: n(a.shape[1]),
                step: n(8),
                body: vec![
                    S::MatrixLoad {
                        matrix: ma.clone(),
                        buffer: ab,
                        offset: add(mul(row, n(a.shape[1])), X::var(&k)),
                        stride: a.shape[1],
                        element: ae,
                    },
                    S::MatrixLoad {
                        matrix: mb.clone(),
                        buffer: bb,
                        offset: add(mul(X::var(&k), n(b.shape[1])), col),
                        stride: b.shape[1],
                        element: be,
                    },
                    S::MatrixMultiplyAccumulate {
                        result: mc.clone(),
                        lhs: ma,
                        rhs: mb,
                        accumulator: mc.clone(),
                    },
                ],
            },
            S::MatrixStore {
                matrix: mc,
                buffer: value(name),
                offset: co,
                stride: b.shape[1],
            },
        ];
        out.push(S::For {
            index: round.clone(),
            start: n(0),
            end: n(fragments.div_ceil(groups)),
            step: n(1),
            body: vec![
                S::Let {
                    name: fragment.clone(),
                    ty: ScalarType::Index,
                    value: add(
                        mul(X::var(&round), n(groups)),
                        X::Builtin(Builtin::SimdGroupIndex),
                    ),
                },
                S::If {
                    condition: X::var(&fragment).index(I::Less, n(fragments)),
                    then_body: body,
                    else_body: vec![],
                },
            ],
        });
        // All SIMD groups must finish their disjoint 8x8 stores before any
        // subsequent whole-tile operation consumes the result.
        out.push(S::Barrier);
        Ok(out)
    }
}
