// Expansion projections for source inputs. Hash the Rust walk independently
// of the syntax lease, including the authored positions of captured bindings.
use super::{expr_tag, optional_expr, word};

fn operand_hash(expr: &contract_syntax::Expr) -> u32 {
    use contract_syntax::Expr;
    let mut hash = 0u32;
    let mut add = |v| hash = hash.wrapping_mul(257).wrapping_add(v);
    for e in expr.walk() {
        add(expr_tag(e));
        add(e.span().line);
        add(e.span().col);
        match e {
            Expr::Ident(n, _) | Expr::Let { name: n, .. } | Expr::Call(n, ..) => word(&mut add, n),
            Expr::Match { var, .. } => word(&mut add, var),
            Expr::Arrow { params, .. } => {
                for n in params {
                    word(&mut add, n);
                }
            }
            Expr::EnumMatch { arms, .. } => {
                for arm in arms {
                    for binding in arm.pattern.bindings() {
                        word(&mut add, binding);
                    }
                }
            }
            _ => {}
        }
    }
    hash
}

fn action_hash(actions: &[contract_syntax::Action], instances: &[u32]) -> u32 {
    use contract_syntax::{Expr, Stmt};
    fn read(e: &Expr, add: &mut impl FnMut(u32)) {
        for operand in e.walk() {
            if let Expr::Ident(name, _) = operand {
                add(58);
                word(add, name);
            }
        }
    }
    fn body(stmts: &[Stmt], add: &mut impl FnMut(u32)) {
        for s in stmts {
            let (tag, name, at) = match s {
                Stmt::Let { name, span, .. } => (0, name.as_str(), span),
                Stmt::Assign { target, span, .. } => (1, target.as_str(), span),
                Stmt::Command { name, span, .. } => (2, name.as_str(), span),
                Stmt::Send { target, span, .. } => (3, target.as_str(), span),
                Stmt::Refresh { target, span } => (4, target.as_str(), span),
                Stmt::More { target, span } => (5, target.as_str(), span),
                Stmt::Retry { target, span } => (6, target.as_str(), span),
                Stmt::If { span, .. } => (7, "", span),
                Stmt::Match { span, .. } => (8, "", span),
                Stmt::MatchArms { span, .. } => (9, "", span),
                Stmt::Call { action, span, .. } => (10, action.as_str(), span),
            };
            add(tag);
            word(add, name);
            if let Stmt::Call {
                args,
                body,
                authored,
                curried,
                binding,
                ..
            } = s
            {
                add(args.len() as u32);
                add(body.len() as u32);
                add(*authored as u32);
                add(*curried as u32);
                add(u32::from(binding.is_some()));
                if let Some(site) = binding {
                    add(site.line);
                    add(site.col);
                }
            }
            add(at.line);
            add(at.col);
            match s {
                Stmt::Let { expr, .. } | Stmt::Assign { expr, .. } => read(expr, add),
                Stmt::Command { args, .. } | Stmt::Send { args, .. } => {
                    for e in args {
                        read(e, add);
                    }
                }
                Stmt::If {
                    cond,
                    then,
                    otherwise,
                    ..
                } => {
                    read(cond, add);
                    body(then, add);
                    body(otherwise, add);
                }
                Stmt::Match {
                    subject,
                    some,
                    none,
                    ..
                } => {
                    read(subject, add);
                    add(182);
                    word(add, &some.0);
                    body(&some.1, add);
                    body(none, add);
                }
                Stmt::MatchArms { subject, arms, .. } => {
                    read(subject, add);
                    for arm in arms {
                        add(83);
                        add(arm.pattern.bindings().len() as u32);
                        for name in arm.pattern.bindings() {
                            word(add, name);
                        }
                        body(&arm.body, add);
                    }
                }
                Stmt::Call {
                    args, body: nested, ..
                } => {
                    for e in args {
                        read(e, add);
                    }
                    body(nested, add);
                }
                Stmt::Refresh { .. } | Stmt::More { .. } | Stmt::Retry { .. } => {}
            }
        }
    }
    let mut hash = 0u32;
    let mut add = |v| hash = hash.wrapping_mul(257).wrapping_add(v);
    assert_eq!(actions.len(), instances.len());
    for (a, &instance) in actions.iter().zip(instances) {
        if instance != 0 {
            add(141);
            add(instance);
        }
        add(49);
        word(&mut add, &a.name);
        for p in &a.params {
            add(48);
            word(&mut add, &p.name);
        }
        body(&a.body, &mut add);
    }
    hash
}

pub(super) fn project(f: contract_syntax::File, mode: &str, src: &str) {
    use contract_syntax::{Expr, Node, inline};
    if mode == "pages" {
        let pages = f.components[0].resources[0].pages.as_ref().unwrap();
        println!(
            "{} {} {}",
            expr_tag(&pages.next),
            operand_hash(&pages.next),
            pages.max_pages
        );
        return;
    }
    if mode == "function" {
        let function = &f.fns[0];
        println!(
            "{} {} {}",
            expr_tag(&function.body),
            operand_hash(&function.body),
            function.span.line
        );
        return;
    }
    if matches!(mode, "tables" | "typed_tables" | "selective_tables") {
        let (exp, errors) = match mode {
            "typed_tables" => inline::expand_typed(&f),
            "selective_tables" => inline::expand_checked_selective(
                &f,
                true,
                &[f.components[1].name.clone()].into_iter().collect(),
            ),
            _ => inline::expand_checked(&f, true),
        };
        assert!(errors.is_empty(), "{src} {errors:?}");
        let mut hash = 0u32;
        let mut add = |v| hash = hash.wrapping_mul(257).wrapping_add(v);
        for i in &exp.instances {
            word(&mut add, &i.component);
            add(i.parent.unwrap_or(u32::MAX));
            if let Some(span) = i.span {
                add(span.line);
                add(span.col);
            }
        }
        for t in &exp.thunks {
            word(&mut add, &t.name);
            let (kind, tag, arm) = match t.owner {
                inline::Owner::Root => (0, 0, 0),
                inline::Owner::Instance => (1, 0, 0),
                inline::Owner::Arm { tag, arm } => (2, tag, u32::from(arm)),
            };
            for v in [kind, tag, arm, t.instance, t.span.line, t.span.col] {
                add(v);
            }
            optional_expr(&mut add, Some(&t.expr));
            if let contract_syntax::Expr::Ident(name, _) = &t.expr {
                word(&mut add, name);
            }
            if let contract_syntax::Expr::Let {
                name, value, body, ..
            } = &t.expr
            {
                use contract_syntax::Expr;
                word(&mut add, name);
                if let Expr::Ident(init, _) = value.as_ref() {
                    word(&mut add, init);
                }
                if let Expr::Binary(_, left, right, _) = body.as_ref() {
                    for read in [left, right] {
                        if let Expr::Ident(name, _) = read.as_ref() {
                            word(&mut add, name);
                        }
                    }
                }
            }
        }
        assert_eq!(exp.root.states.len(), exp.state_instances.len());
        assert_eq!(exp.root.states.len(), exp.owners.len());
        for (i, state) in exp.root.states.iter().enumerate() {
            word(&mut add, &state.name);
            let (kind, tag, arm) = match exp.owners[i] {
                inline::Owner::Root => (0, 0, 0),
                inline::Owner::Instance => (1, 0, 0),
                inline::Owner::Arm { tag, arm } => (2, tag, u32::from(arm)),
            };
            for v in [
                kind,
                tag,
                arm,
                exp.state_instances[i],
                state.span.line,
                state.span.col,
            ] {
                add(v);
            }
            optional_expr(&mut add, Some(&state.expr));
            if let contract_syntax::Expr::Ident(name, _) = &state.expr {
                word(&mut add, name);
            }
        }
        assert!(exp.root.members.lines.is_empty());
        assert!(exp.root.members.props.is_empty());
        assert!(exp.root.members.outer.is_empty());
        for marker in &exp.root.persist {
            add(40);
            word(&mut add, &marker.name);
            add(marker.span.line);
        }
        for resource in &exp.root.resources {
            add(42);
            word(&mut add, &resource.name);
            word(&mut add, &resource.source);
            add(resource.span.line);
            add(resource.span.col);
            for arg in &resource.args {
                optional_expr(&mut add, Some(arg));
                if let contract_syntax::Expr::Ident(name, _) = arg {
                    word(&mut add, name);
                }
            }
            if let Some(gate) = &resource.gate {
                optional_expr(&mut add, Some(gate));
                if let contract_syntax::Expr::Ident(name, _) = gate {
                    word(&mut add, name);
                }
            }
        }
        for mutation in &exp.root.mutations {
            add(46);
            word(&mut add, &mutation.name);
            add(mutation.span.line);
            for (name, site) in &mutation.refreshes {
                word(&mut add, name);
                add(site.col);
            }
        }
        for task in &exp.root.tasks {
            add(52);
            add(task.span.line);
        }
        for node in &exp.root.view {
            let Node::Element { attrs, .. } = node else {
                continue;
            };
            for attr in attrs {
                if attr.name != "handler" {
                    continue;
                }
                add(55);
                optional_expr(&mut add, Some(&attr.value));
                if let Expr::Call(name, args, _) = &attr.value {
                    word(&mut add, name);
                    add(args.len() as u32);
                    for arg in args {
                        optional_expr(&mut add, Some(arg));
                        if let Expr::Ident(id, _) = arg {
                            word(&mut add, id);
                        }
                    }
                }
            }
        }
        println!("{} {} {hash}", exp.instances.len(), exp.thunks.len());
        return;
    }
    if mode == "file_actions" {
        let (called, errors) = inline::calls::expand_file(&f);
        assert!(errors.is_empty(), "{src} {errors:?}");
        let count = called
            .components
            .iter()
            .filter(|c| !c.actions.is_empty())
            .count();
        let actions: Vec<_> = called
            .components
            .iter()
            .flat_map(|c| c.actions.iter().cloned())
            .collect();
        println!(
            "{count} {} {}",
            actions.len(),
            action_hash(&actions, &vec![0; actions.len()])
        );
        return;
    }
    if mode == "roots" {
        let (mut exp, errors) = inline::expand_checked(&f, true);
        assert!(errors.is_empty(), "{src} {errors:?}");
        let before = action_hash(&exp.root.actions, &exp.action_instances);
        inline::hygiene(&mut exp, &f);
        println!(
            "{} {before} {}",
            exp.root.actions.len(),
            action_hash(&exp.root.actions, &exp.action_instances)
        );
        return;
    }
    if mode == "guards" {
        let guard = f.routes.as_ref().unwrap().rows[0].guard.as_ref().unwrap();
        let names = inline::routes::guard_root_resources(&f, &guard.condition);
        println!("{} {}", names.len(), names.join(","));
        return;
    }
    if matches!(mode, "actions" | "hygienic") {
        use contract_syntax::{Expr, Stmt};
        let (exp, errors) = if mode == "hygienic" {
            inline::expand_all(&f, true)
        } else {
            inline::expand_checked(&f, true)
        };
        assert!(errors.is_empty(), "{errors:?}");
        let caller = &exp.root.actions[0];
        let Stmt::Let {
            name: local,
            expr: Expr::Ident(input, _),
            ..
        } = &caller.body[0]
        else {
            panic!()
        };
        let Stmt::Call {
            action,
            args,
            body,
            authored,
            curried,
            ..
        } = &caller.body[1]
        else {
            panic!("{:?}", caller.body)
        };
        let Expr::Ident(actual, _) = &args[0] else {
            panic!()
        };
        let Stmt::Let {
            name: arg,
            expr: Expr::Ident(init, _),
            ..
        } = &body[0]
        else {
            panic!()
        };
        let Stmt::Let {
            name: temp,
            expr: Expr::Ident(read, _),
            ..
        } = &body[1]
        else {
            panic!()
        };
        let Stmt::Assign {
            target,
            expr: Expr::Ident(value, _),
            ..
        } = &body[2]
        else {
            panic!()
        };
        println!(
            "{} {local} {input} {action} {actual} {arg} {init} {temp} {read} {target} {value} {authored} {curried}",
            caller.params[0].name
        );
        return;
    }
    let (exp, errors) = if mode == "typed" {
        inline::expand_typed(&f)
    } else {
        inline::expand_all(&f, true)
    };
    if mode == "errors" {
        let mut line = Vec::new();
        for e in &errors {
            let s = e.span;
            line.push(format!(
                "{} {} {} {} {} {} {} {} {}",
                exp.instances.len(),
                exp.root.view.len(),
                errors.len(),
                s.line,
                s.col,
                s.end_col,
                s.source_id,
                e.id,
                e.message
            ));
        }
        println!("{}", line.join("|"));
        return;
    }
    assert!(errors.is_empty(), "{src} {errors:?}");
    if mode == "regions" {
        let mut line = vec![
            exp.instances.len() as u32,
            exp.region_instances.len() as u32,
        ];
        let mut names = String::new();
        let mut stack: Vec<_> = exp.root.view.iter().rev().collect();
        while let Some(node) = stack.pop() {
            match node {
                Node::Element {
                    instance, children, ..
                } => {
                    line.extend([0, *instance]);
                    stack.extend(children.iter().rev());
                }
                Node::When {
                    tag,
                    cond: Expr::Ident(name, _),
                    then,
                    otherwise,
                    ..
                } => {
                    line.extend([
                        3,
                        *tag,
                        exp.region_instances[tag],
                        then.len() as u32,
                        otherwise.len() as u32,
                    ]);
                    names.push_str(name);
                    stack.extend(otherwise.iter().rev());
                    stack.extend(then.iter().rev());
                }
                Node::MatchArms {
                    tag,
                    subject: Expr::Ident(name, _),
                    arms,
                    ..
                } => {
                    let count = arms.iter().map(|arm| arm.body.len()).sum::<usize>();
                    line.extend([
                        6,
                        *tag,
                        exp.region_instances[tag],
                        arms.len() as u32,
                        count as u32,
                    ]);
                    names.push_str(name);
                    for arm in arms {
                        for binding in arm.pattern.bindings() {
                            names.push_str(binding);
                        }
                    }
                    for arm in arms.iter().rev() {
                        stack.extend(arm.body.iter().rev());
                    }
                }
                Node::Match {
                    tag,
                    subject: Expr::Ident(name, _),
                    some,
                    none,
                    ..
                } => {
                    line.extend([
                        5,
                        *tag,
                        exp.region_instances[tag],
                        some.1.len() as u32,
                        none.len() as u32,
                    ]);
                    names.push_str(name);
                    names.push_str(&some.0);
                    stack.extend(none.iter().rev());
                    stack.extend(some.1.iter().rev());
                }
                Node::Let {
                    name,
                    value: Expr::Ident(init, _),
                    body,
                    ..
                } => {
                    line.extend([9, body.len() as u32]);
                    names.push_str(name);
                    names.push_str(init);
                    stack.extend(body.iter().rev());
                }
                Node::Each {
                    tag,
                    var,
                    key,
                    index,
                    list: Expr::Ident(name, _),
                    body,
                    ..
                } => {
                    line.extend([
                        4,
                        *tag,
                        exp.region_instances[tag],
                        body.len() as u32,
                        u32::from(index.is_some()),
                    ]);
                    names.push_str(name);
                    names.push_str(var);
                    if let Some(i) = index {
                        names.push_str(i);
                    }
                    let base = match key {
                        Expr::Member(base, ..) => base.as_ref(),
                        _ => key,
                    };
                    if let Expr::Ident(id, _) = base {
                        names.push_str(id);
                    }
                    stack.extend(body.iter().rev());
                }
                other => panic!("{other:?}"),
            }
        }
        println!(
            "{} {names}",
            line.iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(" ")
        );
        return;
    }
    let Node::Element {
        positional,
        attrs,
        instance,
        ..
    } = &exp.root.view[0]
    else {
        panic!("{src}")
    };
    let mut e = positional.first().unwrap_or_else(|| &attrs[0].value);
    let hash = operand_hash(e);
    let mut depth = 0;
    let mut typed = 0;
    while let Some(first) = e.operands().next() {
        depth += 1;
        typed += u32::from(matches!(e, Expr::Typed(..)));
        e = first;
    }
    let span = e.span();
    let (tag, name) = match e {
        Expr::Str(s, _) => (1, s.as_str()),
        Expr::Ident(n, _) => (7, n.as_str()),
        Expr::None(_) => (4, "-"),
        Expr::Call(name, args, _) if args.is_empty() => (10, name.as_str()),
        _ => panic!("{e:?}"),
    };
    println!(
        "{} {instance} {depth} {typed} {tag} {} {} {} {} {name} {hash}",
        exp.instances.len(),
        span.line,
        span.col,
        span.end_col,
        span.source_id
    );
}
