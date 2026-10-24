//! [inferred] Draft core extraction for contracts, nominal guards and synchronous resources.
use super::*;

pub(super) fn functions(files: &[File]) -> Vec<&Item> {
    let mut out = Vec::new();
    for file in files {
        for item in &file.items {
            match &item.kind {
                ItemKind::Fn(_) => out.push(item),
                ItemKind::Impl(i) => {
                    for member in &i.items {
                        if let ImplItem::Fn(item) = member {
                            out.push(item);
                        }
                    }
                }
                _ => (),
            }
        }
    }
    out
}
impl Emitter<'_> {
    pub(super) fn synthetic(&self, parent: DefId, name: &str) -> Option<DefId> {
        self.tables.defs.iter().enumerate().find_map(|(i, d)| {
            (d.kind == DefKind::Param
                && d.node.is_none()
                && d.parent == Some(parent)
                && d.name == name)
                .then_some(DefId(i as u32))
        })
    }
    pub(super) fn contracts(&mut self, d: DefId, f: &FnDecl) -> Result<String> {
        let requires = f
            .requires
            .iter()
            .map(|e| {
                if self.shallow {
                    self.shallow_observation(e)
                } else {
                    self.expr(e)
                }
            })
            .collect::<Result<Vec<_>>>()?;
        let ensures = f
            .ensures
            .iter()
            .map(|e| {
                if self.shallow {
                    self.shallow_observation(e)
                } else {
                    self.expr(e)
                }
            })
            .collect::<Result<Vec<_>>>()?;
        let mut exprs = Vec::new();
        for e in &f.ensures {
            let item = Item {
                id: e.id,
                span: e.span,
                docs: vec![],
                attrs: vec![],
                is_pub: false,
                kind: ItemKind::Test(TestDecl {
                    is_property: false,
                    name: String::new(),
                    name_span: e.span,
                    body: Block {
                        id: e.id,
                        span: e.span,
                        stmts: vec![Stmt {
                            id: e.id,
                            span: e.span,
                            kind: StmtKind::Expr(e.clone()),
                        }],
                    },
                }),
            };
            crate::query_support::body(&item, &mut |x| exprs.push(x.clone()), &mut |_| {});
        }
        let mut olds = Vec::new();
        for id in self
            .tables
            .contracts
            .get(&d)
            .map(|c| c.olds.as_slice())
            .unwrap_or(&[])
        {
            let e = exprs.iter().find(|e| e.id == *id).ok_or_else(|| Refusal {
                span: f.name.span,
                message: "missing checked old operand".into(),
            })?;
            let ExprKind::Call { args, .. } = &e.kind else {
                return refuse(e.span, "invalid old operand");
            };
            let [arg] = args.as_slice() else {
                return refuse(e.span, "invalid checked old operand");
            };
            olds.push(format!("({}, {})", id.0, self.expr(arg)?));
        }
        Ok(format!(
            "requires := {}, olds := {}, resultId := {}, ensures := {}",
            list(requires),
            list(olds),
            self.synthetic(d, "result").map_or(0, |d| d.0),
            list(ensures)
        ))
    }
    pub(super) fn nominal(&mut self, method: DefId, args: &[&Expr], span: Span) -> Result<String> {
        let info = self.tables.def(method);
        let family = info.parent.ok_or_else(|| Refusal {
            span,
            message: "missing nominal parent".into(),
        })?;
        if info.name == "inner" {
            return Ok(format!("(.field {} \"inner\")", self.expr(args[0])?));
        }
        let pred = self.files.iter().flat_map(|f| &f.items).find_map(|item| {
            if self.tables.res(item.id) != Some(Res::Def(family)) {
                return None;
            }
            match &item.kind {
                ItemKind::Type(TypeDecl {
                    def:
                        TypeDef::Alias(Type {
                            kind: TypeKind::Refined { pred, .. },
                            ..
                        }),
                    ..
                }) => Some(pred.as_ref()),
                _ => None,
            }
        });
        let pred = match pred {
            Some(p) => format!("(some {})", self.expr(p)?),
            None => "none".into(),
        };
        if self.tables.refinements.contains_key(&family) && pred == "none" {
            return refuse(span, "missing refinement guard");
        }
        Ok(format!(
            "(.nominal {} {} {} {} {})",
            family.0,
            self.synthetic(family, "self").map_or(0, |d| d.0),
            pred,
            info.name == "try_new",
            self.expr(args[0])?
        ))
    }
    pub(super) fn resource_close(&mut self, family: DefId, span: Span) -> Result<DefId> {
        let d = functions(self.files).into_iter().find_map(|item| {
            let d = self.def(item.id, item.span).ok()?;
            let ItemKind::Fn(f) = &item.kind else { return None; };
            let own = f.self_param.as_ref()?;
            let self_def = self.def(own.id, own.span).ok()?;
            (self.tables.def(d).name == "close" && matches!(self.tables.def_types.get(&self_def), Some(Ty::Adt { def, .. }) if *def == family)).then_some(d)
        }).ok_or_else(|| Refusal { span, message: "resource close body missing".into() })?;
        self.pending.insert(d);
        Ok(d)
    }
}
