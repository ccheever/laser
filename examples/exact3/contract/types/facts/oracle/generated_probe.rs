// Compiled inside both refinement modules, with the same syntax,
// labels and data bytes. All observations use the checker interface.
pub(crate) fn generated_probe(
    file: &File,
    types: &Types,
    rs: &[ScalarRefinement],
    seed: u64,
    cond: &Expr,
    calc: &Expr,
    member: &Expr,
    call: &Expr,
) -> (Vec<(u64, u64, bool, u32)>, Vec<(String, String, Span)>) {
    let mut sink = Sink::default();
    let bank: BTreeMap<_, _> = rs.iter().map(|r| (r.target.clone(), r)).collect();
    check_untrusted_ingress(file, types, &bank, &mut sink);
    let mut ch = Checker {
        file,
        types,
        sink: &mut sink,
        by_target: bank,
        fn_summaries: Default::default(),
    };
    let scope = Scope::default();
    let x = Expr::Ident("x".into(), rs[0].span);
    let data = Expr::Ident("value".into(), rs[0].span);
    let point = |n| VarFact {
        num: Interval::point(n),
        seq: SeqFact::Unknown,
    };
    let mut env = FactEnv::from([(
        "x".into(),
        match seed % 6 {
            0 => VarFact::default(),
            1 => VarFact::from_ty(&Ty::Number),
            2 => VarFact::from_kind(&rs[0].kind),
            3 => point(-0.),
            4 => point(0.),
            _ => point(f64::from_bits(seed)),
        },
    )]);
    let yes = ch.narrow_true(cond, &env, &scope);
    let no = ch.narrow_false(cond, &env, &scope);
    let mut out = vec![];
    let mut push = |v: VarFact| {
        out.push((
            v.num.lo.to_bits(),
            v.num.hi.to_bits(),
            v.num.not_nan,
            v.seq as u32,
        ))
    };
    for e in [&yes, &no] {
        push(e.get("x").unwrap().to_owned());
        push(ch.eval_fact(calc, e, &scope))
    }
    // Inequality can leave both branches unchanged. Also vary an
    // ordered test so every iteration exercises the bound transfer.
    let span = rs[0].span;
    let threshold = Expr::Number(f64::from_bits(seed.rotate_left(23)), span);
    let ordered = Expr::Binary(
        contract_syntax::BinOp::Ge,
        Box::new(x.clone()),
        Box::new(threshold),
        span,
    );
    push(
        ch.narrow_true(&ordered, &env, &scope)
            .get("x")
            .unwrap()
            .to_owned(),
    );
    join_envs_into(&mut env, &[&yes, &no]);
    push(env.get("x").unwrap().to_owned());
    push(ch.eval_fact(&data, &env, &scope));
    push(ch.eval_fact(member, &env, &scope));
    ch.verify_expr(&x, &rs[0], &env, &scope);
    ch.check_expr(call, &env, &scope, None);
    ch.check_fns();
    for function in &file.fns {
        let f = ch.fn_summaries.get(&function.name).unwrap().to_owned();
        push(f)
    }
    (
        out,
        sink.errors
            .into_iter()
            .map(|e| (e.id.into(), e.message, e.span))
            .collect(),
    )
}
