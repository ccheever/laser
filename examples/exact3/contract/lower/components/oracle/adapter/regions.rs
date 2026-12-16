#[allow(clippy::too_many_arguments)]
fn region_jobs(
    &mut self,
    kind: u32,
    tag: u32,
    value: &Expr,
    key_expr: Option<&Expr>,
    var: &str,
    index: Option<&str>,
    span: Span,
    parent: Option<NodesId>,
    arm: Option<ArmsId>,
    order: u32,
    scope: &Scope,
    locals: u16,
    limit: Option<crate::keyframes::Limit>,
) -> Result<(Vec<ArmsId>, Scope, Option<Scope>, Option<Option<String>>), LowerError> {
    use exact_plan::RegionKind;
    let mut receipt = [0; 9];
    let mut replies = Vec::with_capacity(18);
    let route = if kind == 0 {
        self.route_entry_var.is_some()
    } else {
        self.declared_routes.is_some()
    };
    let origin = self.origin.is_some();
    let sites = self.sites.is_some();
    let (mut subject, mut key, mut region, mut ty) = (None, None, None, None);
    let (mut inner, mut other, mut previous) = (scope.clone(), None, None);
    let mut arms = Vec::new();
    loop {
        let op = cl_ffi::ffi::cl_sharing_dispatch(
            1,
            0,
            kind,
            origin,
            sites,
            route,
            &replies,
            &mut receipt,
        )
        .unwrap();
        if op == 0 {
            assert_eq!(Some(exact_plan::RegionsId(receipt[3])), region);
            arms.clear();
            arms.push(ArmsId(receipt[6]));
            if receipt[7] != u32::MAX {
                arms.push(ArmsId(receipt[7]));
            }
            break;
        }
        match op {
            1 => subject = Some(self.region_subject(value, scope, locals)?.0),
            2 | 3 => {
                let (body, t) = if op == 2 && self.origin.is_some() {
                    self.origin_subject(value, scope, locals)?
                } else {
                    self.region_subject(value, scope, locals)?
                };
                subject = Some(body);
                ty = Some(t);
            }
            4 => inner.push_each_of(var, index, ty.take().unwrap()),
            5 => key = Some(self.when_key(limit, value)),
            6 => key = Some(self.expr_code(key_expr.unwrap(), &inner, locals)?),
            7 => key = Some(self.b.constant(&exact_plan::Value::Unit)),
            8..=10 => {
                let (kind, count) = match op {
                    8 => (RegionKind::When, 2),
                    9 => (RegionKind::Each, 1),
                    _ => (RegionKind::Match, 2),
                };
                let (id, assigned) = self.b.region(
                    kind,
                    parent,
                    arm,
                    order,
                    subject.take().unwrap(),
                    key.take().unwrap(),
                    count,
                );
                region = Some(id);
                arms = assigned;
            }
            11 => self
                .origin
                .as_mut()
                .unwrap()
                .set_region(value, region.unwrap()),
            12 => self
                .sites
                .as_mut()
                .unwrap()
                .region(tag, span, self.components.active_instance),
            13..=15 => {
                if op == 14 {
                    inner.push_none();
                }
                if op == 15 {
                    inner.push_some_of(var, ty.take().unwrap());
                }
                self.arm_scopes.insert((tag, 0), (arms[0], inner.clone()));
            }
            16 => {
                let mut none = scope.clone();
                none.push_none();
                self.arm_scopes.insert((tag, 1), (arms[1], none.clone()));
                other = Some(none);
            }
            17 => {
                let routes = self.declared_routes.as_ref().unwrap();
                if crate::routes::is_stack_list(value, &routes.slot) {
                    previous = Some(self.route_entry_var.replace(var.to_owned()));
                }
            }
            18 => {
                previous = crate::routes::route_arm_match(value)
                    .map(|name| self.route_arm_name.replace(name))
            }
            _ => panic!("invalid region request"),
        }
        let handle = match op {
            1..=3 => subject.as_ref().unwrap().offset,
            5..=7 => key.as_ref().unwrap().offset,
            8..=10 => region.unwrap().0,
            13..=15 => arms[0].0,
            16 => arms[1].0,
            _ => 0, // Successful unit provider
        };
        replies.extend([op, handle]);
    }
    Ok((arms, inner, other, previous))
}

// Region roots are outside inline fn expansion. The producer still
// supplies live checked bindings and non-leaf syntax traversal.
fn region_subject(
    &mut self,
    e: &Expr,
    scope: &Scope,
    locals: u16,
) -> Result<(exact_plan::Code, Ty), LowerError> {
    use contract_types::Ref;
    use exact_plan::{asm::Arg, Opcode, Operand};
    let reference = if let Expr::Ident(name, _) = e {
        let Some((binding, ty)) = scope.lookup(name) else {
            return self.typed_code(e, scope, locals);
        };
        let (kind, id) = match binding {
            Ref::Slot(i) => (0, self.slots[i as usize].0),
            Ref::Derive(i) => (1, self.derives[i as usize].0),
            Ref::Resource(i) => (2, self.resources[i as usize].0),
            Ref::Mutation(i) => (3, self.mutation_slots[i as usize].0),
            Ref::Prop(i) => match self
                .components
                .active_props
                .get(i as usize)
                .copied()
                .flatten()
            {
                Some(row) => (5, row.0),
                None => return self.typed_code(e, scope, locals),
            },
            Ref::Param(i) if i <= u16::MAX as u32 => (6, i),
            Ref::Item(i) => (7, i as u16 as u32),
            Ref::Index(i) => (8, i as u16 as u32),
            Ref::Bound(i) => (9, i as u16 as u32),
            Ref::Local(i) => (10, i as u16 as u32),
            _ => return self.typed_code(e, scope, locals),
        };
        Some(([7, 0, 0, id, kind], ty.clone()))
    } else if matches!(
        e,
        Expr::Number(..) | Expr::Str(..) | Expr::Bool(..) | Expr::None(_)
    ) {
        None
    } else {
        return self.typed_code(e, scope, locals);
    };
    let shared = if scope.in_action() {
        None
    } else {
        self.shared_expression(e, scope)?
    };
    let (rows, ty) = if let Some((row, t)) = shared {
        ([7, 0, 0, row.0, 1], t)
    } else if let Some(load) = reference {
        load
    } else {
        match e {
            Expr::Number(..) => {
                let (_, row) = crate::components::document_value(e, None).unwrap();
                ([row[5], 0, 0, row[6], row[7]], Ty::Number)
            }
            Expr::Str(x, _) => ([1, 0, 0, self.b.str(x).0, 0], Ty::String),
            Expr::Bool(x, _) => ([3, 0, 0, *x as u32, 0], Ty::Bool),
            Expr::None(_) => ([4, 0, 0, 0, 0], Ty::Option(Box::new(Ty::Unknown))),
            _ => unreachable!(),
        }
    };
    // The scoped projection has one active scope. Constructor children
    // precede the canonical checked root in the type owner.
    let (facts, _type_loan) = crate::components::checked_values([&ty]);
    let type_id = facts[0][0];
    let mut bytes = [0; 10];
    let size = cl_ffi::ffi::cl_sharing_subject(
        1,
        0,
        type_id,
        locals.into(),
        u32::MAX,
        &rows,
        &[],
        &[],
        &mut [0; 10],
        &mut bytes,
    )
    .unwrap();
    assert_ne!(size, u32::MAX);
    // Builder::code accepts only an Asm. Translate the returned
    // instruction operands using Plan's declared wire layout.
    let mut asm = Asm::new();
    for instr in exact_plan::bytecode::instructions(&bytes[..size as usize]) {
        let ins = instr.unwrap();
        if ins.op == Opcode::Return {
            break;
        }
        let args: Vec<_> = ins
            .op
            .operands()
            .iter()
            .zip(ins.args)
            .map(|(kind, v)| match kind {
                Operand::U8 => Arg::U8(v as u8),
                Operand::U16 => Arg::U16(v as u16),
                Operand::U32 => Arg::U32(v as u32),
                Operand::Str => Arg::Str(exact_plan::StrId(v as u32)),
                Operand::Idx(_) => Arg::Idx(v as u32),
                Operand::Enum(_) => Arg::Enum(v as u8),
                Operand::F64 => Arg::F64(ins.number),
            })
            .collect();
        asm.op(ins.op, &args);
    }
    let code = self.b.code(asm);
    let range = &self.b.plan().code[code.offset as usize..][..code.len as usize];
    assert_eq!(range, &bytes[..size as usize]);
    Ok((code, ty))
}
