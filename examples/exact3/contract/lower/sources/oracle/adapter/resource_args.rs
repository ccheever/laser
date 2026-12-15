use crate::{LowerError, Lowerer, graph::Graph};
use contract_syntax::{Component, Expr, OwnedRow};
use contract_types::{Ref, Scope, Ty};

impl Graph {
    fn name(&self, id: u32) -> &[u8] {
        let r = &self.p.rows[id as usize * 6..];
        &self.p.data[r[1] as usize..(r[1] + r[2]) as usize]
    }
    fn walk(&self, argc: u32, router: u32, partition: bool) -> Result<(), (u32, &[u8])> {
        let mut bad = [0];
        let mut seen = vec![0; self.p.rows.len() / 6];
        let mut stack = vec![0; 3 * (seen.len() + 1)];
        loop {
            let status = cl_ffi::cl_sources_launch(
                &self.p.data,
                &self.p.rows,
                &self.edges,
                &self.roots,
                argc,
                router,
                partition,
                &mut seen,
                &mut stack,
                &mut bad,
            )
            .unwrap();
            match status {
                0 => return Ok(()),
                2 => stack.resize(2 * stack.len(), 0),
                30..=34 => return Err((status, self.name(bad[0]))),
                _ => unreachable!(),
            }
        }
    }
}
impl Lowerer<'_> {
    pub(crate) fn resource_args(
        &mut self,
        root: &Component,
        scope: &Scope,
        owned: &[OwnedRow],
        partition: bool,
    ) -> Result<(), LowerError> {
        for (i, r) in root.resources.iter().enumerate() {
            let id = self.resources[i];
            let mounts = crate::pack::index(owned.iter().map(|o| o.name.as_str()), &r.name)
                .and_then(|j| owned[j].shown.as_ref());
            let secret = self.source_secrets.get(&r.source).cloned();
            let argc = u32::try_from(r.args.len()).unwrap();
            let plan = self.b.plan();
            let f = plan.fetch_named(&r.source);
            let flags = [
                r.keep,
                r.transient,
                f.is_some(),
                partition,
                secret.is_some(),
                r.each.is_some(),
                r.pages.is_some(),
                r.gate.is_some(),
                mounts.is_some(),
                r.each.as_ref().is_some_and(|e| e.key.is_some()),
            ]
            .into_iter()
            .enumerate()
            .fold(0, |bits, (j, x)| bits | ((x as u32) << j));
            let (mut method, mut body, mut document) = (String::new(), String::new(), Vec::new());
            let mut g = Graph::default();
            if let Some(f) = f.filter(|_| r.keep) {
                method = plan.str(f.method).into();
                body = plan.str(f.body).into();
                g = Graph::project(
                    root,
                    scope,
                    &self.types.shapes,
                    &self.slots,
                    &self.fns,
                    &r.args,
                    r.gate.as_ref(),
                );
                if body == "json" {
                    let mut params = vec![];
                    for (n, _) in plan.fetch_parts(f.params) {
                        params.extend(g.p.text(n));
                    }
                    let node = cl_ffi::cl_sources_literal(
                        &g.p.data,
                        &g.p.rows,
                        &g.edges,
                        &g.roots[..r.args.len()],
                        &params,
                    )
                    .unwrap();
                    if node != u32::MAX {
                        document.extend(g.name(node));
                    }
                } else {
                    document.extend(plan.str(f.document).as_bytes());
                }
            }
            let mut ops = vec![0; 20 + r.args.len() * 2];
            let count = cl_ffi::cl_resource_args(
                r.source.as_bytes(),
                method.as_bytes(),
                body.as_bytes(),
                &document,
                flags,
                argc,
                r.identity.map_or(u32::MAX, |v| v as u32),
                &mut ops,
            )
            .unwrap();
            crate::pack::reached("resource_args");
            let error = |reason, extra: &[u8]| {
                let mut msg =
                    vec![0; 512 + extra.len() + r.name.len() + r.source.len() + method.len()];
                let n = cl_ffi::cl_sources_resource_message(
                    reason,
                    r.name.as_bytes(),
                    r.source.as_bytes(),
                    method.as_bytes(),
                    extra,
                    &mut msg,
                )
                .unwrap();
                let id = match reason {
                    21 => "lower-resource-keep",
                    22 => "lower-resource-keep-secret",
                    23 => "lower-resource-keep-method",
                    24 | 30..=34 => "lower-resource-keep-identity",
                    25 => "lower-resource-for-source",
                    26 => "lower-pages-source",
                    27 => "lower-resource-context",
                    _ => unreachable!(),
                };
                LowerError {
                    id,
                    message: std::str::from_utf8(&msg[..n as usize]).unwrap().into(),
                    span: if reason == 26 {
                        r.pages.as_ref().unwrap().span
                    } else {
                        r.span
                    },
                }
            };
            let mut inner = scope.clone();
            let mut args = Vec::new();
            let mut cursor = None;
            let params = self.source_params.get(&r.source).cloned();
            for pair in ops[..count as usize * 2].chunks_exact(2) {
                let arg = pair[1] as usize;
                match pair[0] {
                    1 => g
                        .walk(
                            argc,
                            self.b.plan().router.map_or(u32::MAX, |s| s.0),
                            arg != 0,
                        )
                        .map_err(|(code, name)| error(code, name))?,
                    2 => self.b.set_resource_keep(id),
                    3 => {
                        let each = r.each.as_ref().unwrap();
                        let list = self.expr_code(&each.list, scope, 0)?;
                        let item =
                            match contract_types::infer(&each.list, scope, &self.types.shapes) {
                                Ok(Ty::List(t) | Ty::BoundedList(t, _)) => *t,
                                _ => Ty::Unknown,
                            };
                        inner.push(vec![(each.item.clone(), Ref::Param(0), item)]);
                        let element = Expr::Ident(each.item.clone(), each.span);
                        let key = self.expr_code(
                            if arg == 0 {
                                &element
                            } else {
                                each.key.as_ref().unwrap()
                            },
                            &inner,
                            0,
                        )?;
                        self.b.set_resource_each(id, list, key);
                    }
                    4 => {
                        let p = r.pages.as_ref().unwrap();
                        let t = self.types.shapes.page_cursor(p).map_err(|e| LowerError {
                            id: e.id,
                            message: e.message,
                            span: e.span,
                        })?;
                        inner = scope.page_args(p, &t);
                        cursor = Some(t);
                    }
                    5 => {
                        let mut asm = exact_plan::asm::Asm::new();
                        let mut locals = 0;
                        let have = crate::expr::compile(
                            self,
                            &mut asm,
                            &r.args[arg],
                            &inner,
                            &mut locals,
                        )?;
                        if let Some(want) = params.as_ref().and_then(|p| p.get(arg)) {
                            crate::tagged_enums::coerce_id(&mut asm, &have, want);
                        }
                        args.push(self.b.code(asm));
                    }
                    6 => {
                        let range = self.b.args(&args);
                        self.b.set_resource_args(id, range);
                    }
                    7 | 8 => {
                        let s = if arg == 1 { scope } else { &inner };
                        let code = self.expr_code(r.gate.as_ref().unwrap(), s, 0)?;
                        if pair[0] == 8 {
                            let shown = self.expr_code(mounts.unwrap(), s, 0)?;
                            self.b.set_resource_mount(id, code, shown);
                        } else {
                            self.b.set_resource_gate(id, code);
                        }
                    }
                    9 => self.lower_pages(
                        id,
                        &r.name,
                        r.pages.as_ref().unwrap(),
                        cursor.as_ref().unwrap(),
                        scope,
                    )?,
                    10 => self.b.set_resource_context(id, arg as u16),
                    reason => {
                        return Err(error(reason, secret.as_deref().unwrap_or("").as_bytes()));
                    }
                }
            }
        }
        Ok(())
    }
}
