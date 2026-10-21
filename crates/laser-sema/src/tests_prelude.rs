use super::*;
#[test]
fn builtin_intrinsics_mirror_contract_without_parser() {
    let mut t = Tables::default();
    crate::builtins::register(&mut t);
    let source = include_str!("../../../std/prelude.lsr");
    let names = source
        .lines()
        .filter_map(|l| {
            l.split_once("#[intrinsic(\"")
                .map(|(_, s)| s.split('"').next().unwrap())
        })
        .collect::<Vec<_>>();
    let actual = t
        .defs
        .iter()
        .filter_map(|d| d.builtin.as_deref())
        .filter(|s| names.contains(s))
        .collect::<std::collections::HashSet<_>>();
    assert_eq!(actual, names.iter().copied().collect());
    for name in names.iter().filter(|n| n.starts_with("int.")) {
        assert_eq!(
            t.defs
                .iter()
                .filter(|d| d.builtin.as_deref() == Some(name))
                .count(),
            10
        );
    }
    for name in names {
        let d = DefId(
            t.defs
                .iter()
                .position(|d| d.builtin.as_deref() == Some(name))
                .unwrap() as u32,
        );
        assert!(t.fn_sigs.contains_key(&d));
    }
}
#[test]
fn parsed_prelude_agrees_in_names_arity_modes_effects() {
    let mut diags = Diagnostics::new();
    let (file, _) = laser_syntax::parse_file(
        FileId(0),
        include_str!("../../../std/prelude.lsr"),
        0,
        &mut diags,
    );
    clean(&diags);
    let mut checker_diags = Diagnostics::new();
    let checker = crate::check::Checker::new(&mut checker_diags);
    fn visit(i: &Item, checker: &crate::check::Checker<'_>, owner: Option<&str>) {
        let t = &checker.tables;
        if let ItemKind::Fn(f) = &i.kind {
            if let Some(a) = i.attr("intrinsic") {
                if let Some(AttrArg::Str(_, name)) = a.args.first() {
                    let d = DefId(
                        t.defs
                            .iter()
                            .enumerate()
                            .position(|(index, d)| {
                                d.builtin.as_ref() == Some(name)
                                    && owner.is_none_or(|owner| {
                                        !name.starts_with("int.")
                                            || t.method_receivers.get(&DefId(index as u32))
                                                == crate::builtins::primitive(owner).as_ref()
                                    })
                            })
                            .unwrap() as u32,
                    );
                    let s = &t.fn_sigs[&d];
                    assert_eq!(f.name.name, t.def(d).name);
                    assert_eq!(f.params.len(), s.params.len());
                    assert_eq!(f.self_param.as_ref().map(|p| p.mode), s.self_mode);
                    let source = include_str!("../../../std/prelude.lsr");
                    let normalized = |s: &str| {
                        s.chars()
                            .filter(|c| !c.is_whitespace())
                            .collect::<String>()
                            .replace("!{}", "")
                            // Omitted callback returns mean unit in the prelude.
                            .replace("->()", "")
                    };
                    let syntax_type = |ty: &Type| {
                        normalized(&source[ty.span.start as usize..ty.span.end as usize])
                    };
                    for (p, (_, mode, ty)) in f.params.iter().zip(&s.params) {
                        assert_eq!(p.mode, *mode);
                        assert_eq!(
                            syntax_type(&p.ty),
                            normalized(&checker.show(ty)),
                            "{name} parameter"
                        );
                    }
                    assert_eq!(
                        f.ret
                            .as_ref()
                            .map(syntax_type)
                            .unwrap_or_else(|| "()".into()),
                        normalized(&format!(
                            "{}{}",
                            checker.show(&s.ret),
                            t.view_origins
                                .get(&d)
                                .map(|o| format!(
                                    " @{}",
                                    o.parameter
                                        .map(|i| t.def(s.params[i].0).name.as_str())
                                        .unwrap_or("self")
                                ))
                                .unwrap_or_default()
                        )),
                        "{name} result"
                    );
                    let mut effects = f
                        .effects
                        .as_ref()
                        .map(|r| r.effects.iter().map(|e| e.name.clone()).collect::<Vec<_>>())
                        .unwrap_or_default();
                    effects.sort();
                    let mut expected = s
                        .effects
                        .effects
                        .iter()
                        .map(|e| e.name().to_string())
                        .collect::<Vec<_>>();
                    expected.sort();
                    assert_eq!(effects, expected);
                }
            }
        }
        match &i.kind {
            ItemKind::Impl(im) => {
                for m in &im.items {
                    if let ImplItem::Fn(i) = m {
                        let source = include_str!("../../../std/prelude.lsr");
                        let owner =
                            &source[im.for_type.span.start as usize..im.for_type.span.end as usize];
                        visit(i, checker, Some(owner));
                    }
                }
            }
            ItemKind::Resource(r) => {
                for i in &r.signatures {
                    visit(i, checker, None);
                }
            }
            _ => {}
        }
    }
    for item in &file.items {
        visit(item, &checker, None);
    }
}
