//! List operations retain Pilot's order, copied reads, and transferred removals.
//! @ref LLP 0007#build-9-author-frictions--2026-10-24 — P69 closes the native List gaps
use super::*;

impl Fx<'_> {
    pub(super) fn list_builtin(&mut self, op: Builtin, result: &Ty, args: &[Expr]) -> Option<Op> {
        if let Builtin::ListCallback(method, index) = op {
            return Some(self.list_callback(method, index, result, args));
        }
        if !matches!(
            op,
            Builtin::ListInsert
                | Builtin::ListRemove
                | Builtin::ListGet
                | Builtin::ListFirst
                | Builtin::ListContains
                | Builtin::ListIndexOf
                | Builtin::ListSort
                | Builtin::ListTake
                | Builtin::ListSkip
                | Builtin::ListZip
                | Builtin::ListEnumerate
        ) {
            return None;
        }
        let xs = self.expr(&args[0]).code;
        let Ty::List(elem) = &args[0].ty else {
            unreachable!()
        };
        let et = self.types.name(elem);
        let data = list_data(&xs, &args[0].ty);
        let r = match op {
            Builtin::ListInsert | Builtin::ListRemove => {
                let i = self.expr(&args[1]).code;
                let item = if op == Builtin::ListInsert {
                    let item = self.expr(&args[2]);
                    Some(self.consume(item))
                } else {
                    None
                };
                let cmp = if item.is_some() { ">" } else { ">=" };
                let _ = writeln!(
                    self.out,
                    "if ({i} {cmp} ({xs})->len) lsr_trap(\"E_INDEX_OUT_OF_RANGE\", \"collection index outside bounds\");"
                );
                if crate::c_types::is_buf(&args[0].ty) {
                    let _ = writeln!(self.out, "own_buf({xs});");
                }
                if let Some(item) = item {
                    let push = self.types.fn_name(&args[0].ty);
                    let _ = writeln!(
                        self.out,
                        "{{ push_{push}({xs}, {item}); {et} item = ({data})[({xs})->len - 1]; memmove(({data}) + {i} + 1, ({data}) + {i}, (({xs})->len - {i} - 1) * sizeof({et})); ({data})[{i}] = item; }}"
                    );
                    Op {
                        code: "0".into(),
                        temp: false,
                    }
                } else {
                    let r = self.temp(result, &format!("({data})[{i}]"));
                    let _ = writeln!(
                        self.out,
                        "({xs})->len--; memmove(({data}) + {i}, ({data}) + {i} + 1, (({xs})->len - {i}) * sizeof({et})); memset(&({data})[({xs})->len], 0, sizeof({et}));"
                    );
                    r
                }
            }
            Builtin::ListGet | Builtin::ListFirst => {
                let i = if op == Builtin::ListFirst {
                    "0".into()
                } else {
                    self.expr(&args[1]).code
                };
                let r = self.temp(result, "{0}");
                let v = self.types.clone_of(elem, &format!("&({data})[{i}]"));
                let _ = writeln!(
                    self.out,
                    "if ({i} < ({xs})->len) {{ {r}.tag = 1; {r}.u.v1.f0 = {v}; }}",
                    r = r.code
                );
                r
            }
            Builtin::ListContains | Builtin::ListIndexOf => {
                let item = self.expr(&args[1]).code;
                let i = self.fresh("index");
                let eq = self.types.eq_of(elem, &format!("&({data})[{i}]"), &item);
                let r = self.temp(result, "{0}");
                let found = if op == Builtin::ListContains {
                    format!("{} = true;", r.code)
                } else {
                    format!("{r}.tag = 1; {r}.u.v1.f0 = {i};", r = r.code)
                };
                let _ = writeln!(
                    self.out,
                    "for (uint64_t {i}=0; {i}<({xs})->len; {i}++) {{ if ({eq}) {{ {found} break; }} }}"
                );
                r
            }
            Builtin::ListSort => {
                if crate::c_types::is_buf(&args[0].ty) {
                    let _ = writeln!(self.out, "own_buf({xs});");
                }
                let cmp = self.types.cmp_of(elem, "left", "right");
                let _ = writeln!(
                    self.out,
                    "LSR_STABLE_SORT({et}, {data}, ({xs})->len, {cmp});"
                );
                Op {
                    code: "0".into(),
                    temp: false,
                }
            }
            _ => {
                let other = if op == Builtin::ListEnumerate {
                    None
                } else {
                    Some(self.expr(&args[1]).code)
                };
                let out = self.temp(result, "{0}");
                let push = self.types.fn_name(result);
                let i = self.fresh("index");
                let start = if op == Builtin::ListSkip {
                    format!("lsr_min({}, ({xs})->len)", other.as_ref().unwrap())
                } else {
                    "0".into()
                };
                let end = match op {
                    Builtin::ListTake => {
                        format!("lsr_min({}, ({xs})->len)", other.as_ref().unwrap())
                    }
                    Builtin::ListZip => {
                        format!("lsr_min(({})->len, ({xs})->len)", other.as_ref().unwrap())
                    }
                    _ => format!("({xs})->len"),
                };
                let item = self.types.clone_of(elem, &format!("&({data})[{i}]"));
                let value = if matches!(op, Builtin::ListZip | Builtin::ListEnumerate) {
                    let Ty::List(pair) = result else {
                        unreachable!()
                    };
                    let pair_ty = self.types.name(pair);
                    let (a, b) = if op == Builtin::ListZip {
                        let Ty::List(other_ty) = &args[1].ty else {
                            unreachable!()
                        };
                        (
                            item,
                            self.types.clone_of(
                                other_ty,
                                &format!(
                                    "&({})[{i}]",
                                    list_data(other.as_ref().unwrap(), &args[1].ty)
                                ),
                            ),
                        )
                    } else {
                        (i.clone(), item)
                    };
                    format!("({pair_ty}){{ .f0 = {a}, .f1 = {b} }}")
                } else {
                    item
                };
                let _ = writeln!(
                    self.out,
                    "for (uint64_t {i}={start}; {i}<{end}; {i}++) push_{push}(&{}, {value});",
                    out.code
                );
                out
            }
        };
        Some(r)
    }
}

impl Fx<'_> {
    fn list_callback(
        &mut self,
        method: ListCallback,
        target: CallbackTarget,
        result: &Ty,
        args: &[Expr],
    ) -> Op {
        use ListCallback::*;
        let xs = self.expr(&args[0]).code;
        let tag = if matches!(target, CallbackTarget::Dynamic(_)) {
            Some(self.expr(args.last().unwrap()).code)
        } else {
            None
        };
        let Ty::List(elem) = &args[0].ty else {
            unreachable!()
        };
        if method == SortBy && crate::c_types::is_buf(&args[0].ty) {
            let _ = writeln!(self.out, "own_buf({xs});");
        }
        let data = list_data(&xs, &args[0].ty);
        let r = if method == Fold {
            let acc = self.expr(&args[1]);
            let acc = self.consume(acc);
            self.temp(result, &acc)
        } else {
            self.temp(result, if method == All { "true" } else { "{0}" })
        };
        let i = self.fresh("index");
        let item = format!("({data})[{i}]");
        let call = callback_call(self.p, target, tag.as_deref(), &[item.clone()]);
        let body = match method {
            Map => {
                let push = self.types.fn_name(result);
                format!("push_{push}(&{}, {call});", r.code)
            }
            Filter => {
                let push = self.types.fn_name(result);
                format!("if ({call}) push_{push}(&{}, ({data})[{i}]);", r.code)
            }
            Any | All => format!(
                "if ({}({call})) {{ {} = {}; break; }}",
                if method == All { "!" } else { "" },
                r.code,
                method == Any
            ),
            Fold => format!(
                "{} = {};",
                r.code,
                callback_call(self.p, target, tag.as_deref(), &[r.code.clone(), item])
            ),
            Each => format!("{call};"),
            Find => format!(
                "if ({call}) {{ {r}.tag=1; {r}.u.v1.f0=({data})[{i}]; break; }}",
                r = r.code
            ),
            SortBy => {
                let et = self.types.name(elem);
                let call = callback_call(
                    self.p,
                    target,
                    tag.as_deref(),
                    &["*left".into(), "*right".into()],
                );
                let _ = writeln!(
                    self.out,
                    "LSR_STABLE_SORT({et}, {data}, ({xs})->len, ((int)({call}).tag - 1));"
                );
                return r;
            }
        };
        let start = 0;
        let _ = writeln!(
            self.out,
            "for (uint64_t {i}={start}; {i}<({xs})->len; {i}++) {{ {body} }}"
        );
        r
    }
}

fn list_data(xs: &str, ty: &Ty) -> String {
    if crate::c_types::is_buf(ty) {
        format!("buf_data({xs})")
    } else {
        format!("({xs})->ptr")
    }
}

fn callback_call(
    p: &Program,
    target: CallbackTarget,
    tag: Option<&str>,
    args: &[String],
) -> String {
    let f = p.callback_function(target);
    let mut values: Vec<_> = f
        .params
        .iter()
        .zip(args)
        .map(|(local, arg)| {
            if f.locals[*local].hold == Hold::Owned {
                arg.clone()
            } else {
                format!("&({arg})")
            }
        })
        .collect();
    let name = match target {
        CallbackTarget::Static(_) => format!("f_{}", f.name),
        CallbackTarget::Dynamic(i) => {
            values.insert(0, tag.unwrap().into());
            format!("callback_{i}")
        }
    };
    format!("{name}({})", values.join(", "))
}

pub(super) fn dispatchers(p: &Program, types: &mut Types) -> String {
    let mut out = String::new();
    for (i, set) in p.callback_sets.iter().enumerate() {
        let f = &p.functions[set[0]];
        let ret = types.name(&f.ret);
        let mut params = vec!["uint64_t tag".into()];
        let mut args = vec![];
        for (j, local) in f.params.iter().enumerate() {
            let l = &f.locals[*local];
            let t = types.name(&l.ty);
            params.push(format!(
                "{t} {}arg{j}",
                if l.hold == Hold::Owned { "" } else { "*" }
            ));
            args.push(format!("arg{j}"));
        }
        let _ = writeln!(
            out,
            "static {ret} callback_{i}({}) {{ switch (tag) {{",
            params.join(", ")
        );
        for index in set {
            let _ = writeln!(
                out,
                "case {index}: return f_{}({});",
                p.functions[*index].name,
                args.join(", ")
            );
        }
        out.push_str(
            "default: lsr_trap(\"E_NOT_CALLABLE\", \"invalid native function handle\"); } }\n",
        );
    }
    out
}
