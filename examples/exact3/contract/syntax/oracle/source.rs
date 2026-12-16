// Project public syntax fields independently from the K document reader.
use std::io::{self, Read};

use contract_syntax::{PropertyDecl, PropertyForm, PropertyKind, PropertyTest, PropertyValue};

fn word(add: &mut impl FnMut(u32), s: &str) {
    for b in s.bytes() {
        add(u32::from(b))
    }
}

fn number(add: &mut impl FnMut(u32), n: f64) {
    add(n.to_bits() as u32);
    add((n.to_bits() >> 32) as u32);
}

fn property_value(add: &mut impl FnMut(u32), value: &PropertyValue) {
    match value {
        PropertyValue::Number(n) => {
            add(0);
            number(add, *n);
        }
        PropertyValue::String(s) => {
            add(1);
            word(add, s);
        }
        PropertyValue::Bool(b) => {
            add(2);
            add(u32::from(*b));
        }
        PropertyValue::None => add(3),
        PropertyValue::Some => add(4),
        PropertyValue::EmptyList => add(5),
    }
}

fn properties(add: &mut impl FnMut(u32), properties: &[PropertyDecl]) {
    for prop in properties {
        add(prop.span.line);
        add(prop.span.col);
        word(add, &prop.name);
        match &prop.kind {
            PropertyKind::Always => add(0),
            PropertyKind::After(action) => {
                add(1);
                word(add, action);
            }
            PropertyKind::Clock => add(2),
            PropertyKind::NeverRefuses => add(3),
        }
        add(prop.lines.len() as u32);
        for line in &prop.lines {
            add(line.span.line);
            add(line.span.col);
            match &line.form {
                PropertyForm::Hold { name, test } => {
                    add(0);
                    word(add, name);
                    match test {
                        PropertyTest::Equal(v) => {
                            add(0);
                            property_value(add, v);
                        }
                        PropertyTest::Old => add(1),
                        PropertyTest::Add(n) => {
                            add(2);
                            number(add, *n);
                        }
                        PropertyTest::Subtract(n) => {
                            add(3);
                            number(add, *n);
                        }
                        PropertyTest::NotOld => add(4),
                        PropertyTest::In(values) => {
                            add(5);
                            add(values.len() as u32);
                            for v in values {
                                property_value(add, v);
                            }
                        }
                        PropertyTest::AtLeast(n) => {
                            add(6);
                            number(add, *n);
                        }
                        PropertyTest::AtMost(n) => {
                            add(7);
                            number(add, *n);
                        }
                        PropertyTest::Whole => add(8),
                        PropertyTest::Stays(v) => {
                            add(9);
                            property_value(add, v);
                        }
                    }
                }
                PropertyForm::Expr(e) => {
                    add(1);
                    add(e.span().line);
                    add(e.span().col);
                }
                PropertyForm::OnlyWrites(names) => {
                    add(2);
                    add(names.len() as u32);
                    for name in names {
                        word(add, name);
                    }
                }
                PropertyForm::Command { name, args } => {
                    add(3);
                    word(add, name);
                    add(args.len() as u32);
                    for v in args {
                        property_value(add, v);
                    }
                }
            }
        }
    }
}

fn expr_tag(expr: &contract_syntax::Expr) -> u32 {
    use contract_syntax::Expr;
    match expr {
        Expr::Number(..) => 0,
        Expr::Str(..) => 1,
        Expr::Template(..) => 2,
        Expr::Bool(..) => 3,
        Expr::None(..) => 4,
        Expr::List(..) => 5,
        Expr::Some(..) => 6,
        Expr::Ident(..) => 7,
        Expr::Member(..) => 8,
        Expr::RecordUpdate { .. } => 9,
        Expr::Call(..) => 10,
        Expr::NamedArg(..) => 11,
        Expr::Unary(..) => 12,
        Expr::Binary(..) => 13,
        Expr::Ternary(..) => 14,
        Expr::Match { .. } => 15,
        Expr::ParseId { .. } => 16,
        Expr::EnumVariant { .. } => 17,
        Expr::EnumMatch { .. } => 18,
        Expr::Hole(..) => 19,
        Expr::OutcomeIs { .. } => 20,
        Expr::Arrow { .. } => 21,
        Expr::Let { .. } => 22,
        Expr::Typed(..) => 23,
    }
}

fn optional_expr(add: &mut impl FnMut(u32), expr: Option<&contract_syntax::Expr>) {
    if let Some(expr) = expr {
        add(expr_tag(expr) + 1);
        add(expr.span().line);
        add(expr.span().col);
    } else {
        add(0);
    }
}

fn derive_calls(add: &mut impl FnMut(u32), mut e: &contract_syntax::Expr) {
    use contract_syntax::Expr;
    while let Expr::Call(name, args, _) = e {
        word(add, name);
        add(args.len() as u32);
        for arg in args {
            optional_expr(add, Some(arg));
            match arg {
                Expr::Arrow { params, body, .. } => {
                    for param in params {
                        word(add, param);
                    }
                    optional_expr(add, Some(body));
                }
                Expr::Number(n, _) => number(add, *n),
                Expr::Str(s, _) => word(add, s),
                _ => {}
            }
        }
        let Some(first) = args.first() else { break };
        e = first;
    }
}

fn extensions(add: &mut impl FnMut(u32), file: &contract_syntax::File) {
    use contract_syntax::TypeExpr;
    if let Some(routes) = &file.routes {
        for route in &routes.rows {
            if let Some(name) = &route.component {
                add(106);
                word(add, name);
            }
            for field in &route.fields {
                add(55);
                word(add, &field.name);
                optional_expr(add, Some(&field.value));
            }
        }
    }
    for component in &file.components {
        for line in &component.members.lines {
            add(132);
            word(add, &component.name);
            word(add, &line.path);
            add(line.span.line);
            add(line.span.col);
            let at = line.at;
            for n in [
                at.states, at.persist, at.derives, at.resources, at.mutations, at.actions,
                at.tasks, at.sequences,
            ] {
                add(n as u32);
            }
        }
    }
    for c in &file.components {
        for tool in &c.tools {
            add(165);
            word(add, &tool.name);
            add(tool.consequence as u32);
            add(tool.additive as u32);
            add(tool.idempotent as u32);
            add(tool.closed as u32);
            word(add, &tool.description);
            word(add, &tool.action.0);
            add(tool.action.1.line);
            add(tool.action.1.col);
            for e in [&tool.returns, &tool.fails, &tool.available] {
                optional_expr(add, e.as_ref());
            }
            add(tool.span.line);
        }
        for binding in &c.derives {
            add(41);
            word(add, &binding.name);
            optional_expr(add, Some(&binding.expr));
            add(binding.span.line);
            derive_calls(add, &binding.expr);
        }
        for clause in &c.requires {
            add(75);
            optional_expr(add, Some(&clause.expr));
            add(clause.span.line);
        }
        for action in &c.actions {
            for clause in &action.requires {
                add(49);
                word(add, &action.name);
                add(action.body.len() as u32);
                optional_expr(add, Some(&clause.expr));
                add(clause.span.line);
            }
        }
        properties(add, &c.properties);
        for seq in &c.sequences {
            add(156);
            word(add, &seq.name);
            add(seq.span.line);
            for e in [seq.gate.as_ref(), seq.key.as_ref(), Some(&seq.tracks)] {
                optional_expr(add, e);
            }
            for (key, value, at) in &seq.options {
                word(add, key);
                optional_expr(add, Some(value));
                add(at.col);
            }
            if let Some((action, at)) = &seq.ended {
                word(add, action);
                add(at.col);
            }
        }
        for p in &c.params.list {
            add(142);
            word(add, &p.name);
            word(add, &p.kind);
            word(add, &p.default);
            add(p.span.line);
            add(p.default_span.col);
            for attr in &p.attrs {
                add(143);
                word(add, &attr.name);
                add(attr.span.col);
                match &attr.value {
                    contract_syntax::params::ParamValue::Str(value) => {
                        add(0);
                        word(add, value);
                    }
                    contract_syntax::params::ParamValue::Number(n) => {
                        add(1);
                        number(add, *n);
                    }
                }
            }
        }
        for part in &c.anatomy.parts {
            add(14);
            word(add, &part.name);
            add(part.span.line);
            for (name, site) in &part.groups {
                word(add, name);
                add(site.col);
            }
        }
        for mark in &c.anatomy.marks {
            add(15);
            word(add, &mark.part);
            add(mark.span.line);
            add(mark.span.col);
            add(mark.node.line);
            add(mark.node.col);
            add(u32::from(mark.own));
        }
    }
    if let Some(block) = &file.members {
        add(134);
        word(add, &block.name);
        add(block.span.line);
        for n in [
            block.states.len(), block.persist.len(), block.derives.len(), block.resources.len(),
            block.mutations.len(), block.actions.len(), block.tasks.len(), block.sequences.len(),
        ] {
            add(n as u32);
        }
    }
    for entry in &file.deferred {
        add(135);
        word(add, &entry.name);
        add(u32::from(entry.if_action));
        add(u32::from(entry.in_block));
        word(add, entry.error.id);
        word(add, &entry.error.message);
        let at = entry.error.span;
        for n in [at.line, at.col, at.end_col, at.source_id] {
            add(n);
        }
    }
    fn tag(ty: &TypeExpr) -> u32 {
        match ty {
            TypeExpr::Enum(..) => 0,
            TypeExpr::Id(..) => 1,
            TypeExpr::Named(..) => 2,
            TypeExpr::Option(..) => 3,
            TypeExpr::List(..) => 4,
            TypeExpr::BoundedList(..) => 5,
            TypeExpr::Action(..) => 6,
            TypeExpr::Infer(..) => 7,
        }
    }
    for component in &file.components {
        for prop in &component.props {
            add(48);
            word(add, &prop.name);
            add(prop.span.line);
            add(prop.span.col);
            add(prop.ty.as_ref().map_or(0, |ty| 1 + tag(ty)));
            if let Some(TypeExpr::Action(Some(args), span)) = &prop.ty {
                add(38);
                add(span.line);
                word(add, &prop.name);
                add(args.len() as u32);
                for arg in args {
                    add(tag(arg));
                }
            }
        }
    }
    if let Some(v) = file.vnext() {
        for (name, vocab) in &v.enum_vocabs {
            add(88);
            word(add, name);
            add(vocab.span.line);
            add(vocab.span.col);
            add(vocab.values.len() as u32);
            for value in &vocab.values {
                word(add, value);
            }
            add(u32::from(vocab.default.is_some()));
            if let Some(value) = &vocab.default {
                word(add, value);
            }
        }
        if let Some(app) = &v.app {
            use contract_syntax::AppCapability::*;
            add(98);
            word(add, &app.root);
            add(app.span.line);
            add(app.span.col);
            add(app.capabilities.len() as u32);
            for grant in &app.capabilities {
                let (kind, name, site) = match grant {
                    Http(s, at) => (0, Some(s), at),
                    Routes(at) => (1, None, at),
                    Timers(at) => (2, None, at),
                    Storage(at) => (3, None, at),
                    Named(s, at) => (4, Some(s), at),
                };
                add(kind);
                if let Some(s) = name {
                    word(add, s);
                }
                for n in [site.line, site.col, site.end_col, site.source_id] {
                    add(n);
                }
            }
        }
        for rule in &v.refinements {
            use contract_syntax::{RefinementKind, RefinementTarget};
            add(90);
            add(rule.span.line);
            add(rule.span.col);
            match &rule.target {
                RefinementTarget::Prop { component, prop } => {
                    add(1);
                    word(add, component);
                    word(add, prop);
                }
                RefinementTarget::State { component, state } => {
                    add(2);
                    word(add, component);
                    word(add, state);
                }
                RefinementTarget::Data { name } => {
                    add(6);
                    word(add, name);
                }
                RefinementTarget::ShapeField { shape, field } => {
                    add(0);
                    word(add, shape);
                    word(add, field);
                }
                RefinementTarget::FnParam { func, param } => {
                    add(3);
                    word(add, func);
                    word(add, param);
                }
                RefinementTarget::FnRet { func } => {
                    add(4);
                    word(add, func);
                }
                RefinementTarget::ActionParam { component, action, param } => {
                    add(5);
                    word(add, component);
                    word(add, action);
                    word(add, param);
                }
            }
            match rule.kind {
                RefinementKind::Range { min, max } => {
                    add(0);
                    number(add, min);
                    number(add, max);
                }
                RefinementKind::NonEmpty => add(1),
            }
        }
        for ((component, name), expr) in &v.prop_defaults {
            add(187);
            word(add, component);
            word(add, name);
            optional_expr(add, Some(expr));
        }
        for ((component, key), fragment) in &v.fragments {
            add(189);
            word(add, component);
            word(add, key);
            word(add, &fragment.name);
            add(fragment.span.line);
            for param in &fragment.params {
                word(add, &param.name);
                add(param.span.col);
                add(param.ty.as_ref().map_or(0, |ty| 1 + tag(ty)));
            }
            add(fragment.body.len() as u32);
            for child in &fragment.body {
                add(child.span().line);
                add(child.span().col);
                if let contract_syntax::Node::Element { tag, .. } = child {
                    word(add, tag);
                }
            }
        }
        for (name, slots) in &v.named_slots {
            add(190);
            word(add, name);
            for slot in slots {
                add(12);
                word(add, slot);
            }
        }
        for site in &v.holes {
            for n in [19, site.line, site.col, site.end_col, site.source_id] {
                add(n);
            }
        }
        for (name, chrome) in &v.chrome {
            add(93);
            word(add, name);
            add(chrome.span.line);
            for e in [&chrome.title, &chrome.tab_bar, &chrome.bar] {
                optional_expr(add, e.as_ref());
            }
            add(u32::from(chrome.scroll_edge_primary));
        }
        for ((group, endpoint), lowered) in &v.api_aliases {
            add(192);
            for s in [group, endpoint, lowered] {
                word(add, s);
            }
        }
        if !v.api_aliases.is_empty() {
            for (name, ty) in &v.source_shapes {
                add(193);
                word(add, name);
                add(tag(ty));
            }
        }
    }
    for test in file.asserts() {
        add(94);
        add(test.span.line);
        optional_expr(add, Some(&test.lhs));
        optional_expr(add, test.rhs.as_ref());
    }
    for preview in file.previews() {
        add(97);
        add(preview.span.line);
        word(add, &preview.name);
        add(preview.options.len() as u32);
        for attr in &preview.options {
            word(add, &attr.name);
            optional_expr(add, Some(&attr.value));
        }
        add(preview.provides.len() as u32);
        for binding in &preview.provides {
            word(add, &binding.name);
            optional_expr(add, Some(&binding.expr));
        }
        add(preview.body.len() as u32);
    }
    for data in file.data_decls() {
        add(87);
        add(data.span.line);
        word(add, &data.name);
        add(tag(&data.ty));
        word(add, &data.path);
        optional_expr(add, data.inline_expr.as_ref());
        add(data.path_span.line);
        add(data.path_span.col);
        add(u32::from(data.loaded.is_some()));
    }
}

fn literals(add: &mut impl FnMut(u32), attrs: &[contract_syntax::Attr], sites: bool) {
    use contract_syntax::Expr;
    add(attrs.len() as u32);
    for attr in attrs {
        if sites {
            add(attr.span.line);
            add(attr.span.col);
            add(u32::from(attr.written));
        }
        for byte in attr.name.bytes() {
            add(byte as u32);
        }
        match &attr.value {
            Expr::Number(n, _) => {
                add(0);
                add(n.to_bits() as u32);
                add((n.to_bits() >> 32) as u32);
            }
            Expr::Bool(b, _) => {
                add(3);
                add(u32::from(*b));
                add(0);
            }
            Expr::Str(s, _) | Expr::Ident(s, _) => {
                add(if matches!(attr.value, Expr::Str(..)) { 1 } else { 7 });
                for byte in s.bytes() {
                    add(byte as u32);
                }
            }
            other => {
                add(expr_tag(other));
                add(attr.value.span().line);
                add(attr.value.span().col);
            }
        }
    }
}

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
            if let Stmt::Call { args, body, authored, curried, binding, .. } = s {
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
                    for e in args { read(e, add); }
                }
                Stmt::If { cond, then, otherwise, .. } => {
                    read(cond, add);
                    body(then, add);
                    body(otherwise, add);
                }
                Stmt::Match { subject, some, none, .. } => {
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
                        for name in arm.pattern.bindings() { word(add, name); }
                        body(&arm.body, add);
                    }
                }
                Stmt::Call { args, body: nested, .. } => {
                    for e in args { read(e, add); }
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

fn main() {
    let mut inputs = String::new();
    io::stdin().read_to_string(&mut inputs).unwrap();
    let mode = std::env::args().nth(1);
    for src in inputs.split_terminator('\0') {
        if mode.as_deref() == Some("diagnostics") {
            let errors = contract_syntax::parse_source_all(src, 47).unwrap_err();
            let mut hash = 0u32;
            let mut size = 0;
            let mut add = |n: u32| hash = hash.wrapping_mul(257).wrapping_add(n);
            for e in &errors {
                for n in [e.span.line, e.span.col, e.span.end_col, e.span.source_id] {
                    add(n);
                }
                for s in [e.id, e.message.as_str()] {
                    size += s.len();
                    add(s.len() as u32);
                    word(&mut add, s);
                }
            }
            println!("{} {size} {hash}", errors.len());
            continue;
        }
        match contract_syntax::parse_source(src, 47) {
            Ok(f) if mode.is_some() => {
                use contract_syntax::{Expr, Node, inline};
                if mode.as_deref() == Some("pages") {
                    let pages = f.components[0].resources[0].pages.as_ref().unwrap();
                    println!("{} {} {}", expr_tag(&pages.next), operand_hash(&pages.next), pages.max_pages);
                    continue;
                }
                if mode.as_deref() == Some("function") {
                    let function = &f.fns[0];
                    println!("{} {} {}", expr_tag(&function.body), operand_hash(&function.body), function.span.line);
                    continue;
                }
                if matches!(mode.as_deref(), Some("tables" | "typed_tables" | "selective_tables")) {
                    let (exp, errors) = match mode.as_deref().unwrap() {
                        "typed_tables" => inline::expand_typed(&f),
                        "selective_tables" => inline::expand_checked_selective(
                            &f, true, &[f.components[1].name.clone()].into_iter().collect(),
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
                        if let contract_syntax::Expr::Let { name, value, body, .. } = &t.expr {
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
                        for v in [kind, tag, arm, exp.state_instances[i], state.span.line, state.span.col] {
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
                    }
                    for task in &exp.root.tasks {
                        add(52);
                        add(task.span.line);
                    }
                    for node in &exp.root.view {
                        let Node::Element { attrs, .. } = node else { continue };
                        for attr in attrs {
                            if attr.name != "handler" { continue }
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
                    continue;
                }
                if mode.as_deref() == Some("file_actions") {
                    let (called, errors) = inline::calls::expand_file(&f);
                    assert!(errors.is_empty(), "{src} {errors:?}");
                    let count = called.components.iter().filter(|c| !c.actions.is_empty()).count();
                    let actions: Vec<_> = called.components.iter().flat_map(|c| c.actions.iter().cloned()).collect();
                    println!("{count} {} {}", actions.len(), action_hash(&actions, &vec![0; actions.len()]));
                    continue;
                }
                if mode.as_deref() == Some("roots") {
                    let (mut exp, errors) = inline::expand_checked(&f, true);
                    assert!(errors.is_empty(), "{src} {errors:?}");
                    let before = action_hash(&exp.root.actions, &exp.action_instances);
                    inline::hygiene(&mut exp, &f);
                    println!("{} {before} {}", exp.root.actions.len(), action_hash(&exp.root.actions, &exp.action_instances));
                    continue;
                }
                if mode.as_deref() == Some("guards") {
                    let guard = f.routes.as_ref().unwrap().rows[0].guard.as_ref().unwrap();
                    let names = inline::routes::guard_root_resources(&f, &guard.condition);
                    println!("{} {}", names.len(), names.join(","));
                    continue;
                }
                if matches!(mode.as_deref(), Some("actions" | "hygienic")) {
                    use contract_syntax::{Expr, Stmt};
                    let (exp, errors) = if mode.as_deref() == Some("hygienic") {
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
                    continue;
                }
                let (exp, errors) = if mode.as_deref() == Some("typed") {
                    inline::expand_typed(&f)
                } else {
                    inline::expand_all(&f, true)
                };
                if mode.as_deref() == Some("errors") {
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
                    continue;
                }
                assert!(errors.is_empty(), "{src} {errors:?}");
                if mode.as_deref() == Some("regions") {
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
                            Node::MatchArms { tag, subject: Expr::Ident(name, _), arms, .. } => {
                                let count = arms.iter().map(|arm| arm.body.len()).sum::<usize>();
                                line.extend([6, *tag, exp.region_instances[tag], arms.len() as u32, count as u32]);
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
                            Node::Match { tag, subject: Expr::Ident(name, _), some, none, .. } => {
                                line.extend([5, *tag, exp.region_instances[tag], some.1.len() as u32, none.len() as u32]);
                                names.push_str(name);
                                names.push_str(&some.0);
                                stack.extend(none.iter().rev());
                                stack.extend(some.1.iter().rev());
                            }
                            Node::Let { name, value: Expr::Ident(init, _), body, .. } => {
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
                    continue;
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
            Ok(f) => println!(
                "0 {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
                f.names.extents.len(),
                f.names.names.len(),
                f.names.sources.len(),
                f.names.margin_values.len(),
                {
                    let mut hash = 0u32;
                    let mut add = |v| hash = hash.wrapping_mul(257).wrapping_add(v);
                    for (key, (span, value)) in &f.names.margin_values {
                        for s in [key, span] {
                            for n in [s.line, s.col, s.end_col, s.source_id] {
                                add(n);
                            }
                        }
                        for byte in value.bytes() {
                            add(byte as u32);
                        }
                    }
                    hash
                },
                f.uses.len(),
                f.fonts.len(),
                f.sounds.len(),
                f.shapes.len(),
                f.enums.len(),
                f.shapes.iter().map(|s| s.fields.len()).sum::<usize>(),
                f.enums.iter().map(|e| e.variants.len()).sum::<usize>(),
                f.styles.len(),
                {
                    let mut hash = 0u32;
                    let mut add = |v| hash = hash.wrapping_mul(257).wrapping_add(v);
                    for style in &f.styles {
                        for byte in style.name.bytes() {
                            add(byte as u32);
                        }
                        if let Some(base) = &style.base {
                            add(101);
                            word(&mut add, base);
                        }
                        for param in &style.params {
                            add(102);
                            word(&mut add, &param.name);
                            add(param.span.line);
                            add(param.span.col);
                            add(u32::from(param.ty.is_some()));
                        }
                        if !style.reduced_motion.is_empty() {
                            add(103);
                            literals(&mut add, &style.reduced_motion, true);
                        }
                        literals(&mut add, &style.attrs, false);
                    }
                    for (field, entries) in [(8, &f.decorations), (10, &f.atoms)] {
                        for style in entries {
                            add(field);
                            add(style.span.line);
                            word(&mut add, &style.name);
                            literals(&mut add, &style.attrs, true);
                        }
                    }
                    for profile in &f.color_profiles {
                        add(107);
                        add(profile.span.line);
                        word(&mut add, &profile.name);
                        literals(&mut add, &profile.attrs, true);
                    }
                    if let Some(theme) = &f.theme {
                        add(108);
                        add(theme.span.line);
                        literals(&mut add, &theme.entries, true);
                    }
                    hash
                },
                f.keyframes.len(),
                {
                    let mut hash = 0u32;
                    let mut add = |v| hash = hash.wrapping_mul(257).wrapping_add(v);
                    for group in &f.keyframes {
                        add(group.frames.len() as u32);
                        for frame in &group.frames {
                            add(frame.selectors.len() as u32);
                            for offset in &frame.selectors {
                                add(offset.to_bits() as u32);
                                add((offset.to_bits() >> 32) as u32);
                            }
                            add(frame.attrs.len() as u32);
                            for attr in &frame.attrs {
                                add(attr.name.len() as u32);
                                use contract_syntax::Expr;
                                match &attr.value {
                                    Expr::Number(n, _) => {
                                        add(0);
                                        add(n.to_bits() as u32);
                                        add((n.to_bits() >> 32) as u32);
                                    }
                                    Expr::Str(..) => add(1),
                                    Expr::Call(..) => add(10),
                                    _ => unreachable!(),
                                }
                            }
                        }
                    }
                    hash
                },
                f.timelines.len(),
                {
                    use contract_syntax::{Expr, TaskKind};
                    let mut hash = 0u32;
                    let mut add = |v| hash = hash.wrapping_mul(257).wrapping_add(v);
                    for component in &f.components {
                        for task in &component.tasks {
                            add(match task.kind {
                                TaskKind::Every => 1,
                                TaskKind::After => 2,
                                TaskKind::Frame => 3,
                                TaskKind::Change => 4,
                            });
                            add(task.gate.is_some() as u32);
                            add(task.key.is_some() as u32);
                            for name in [&task.name, &task.timer.1] {
                                for byte in name.bytes() {
                                    add(byte as u32);
                                }
                            }
                            if let Expr::Number(n, _) = task.timer.0 {
                                add(n.to_bits() as u32);
                                add((n.to_bits() >> 32) as u32);
                            }
                            add(task.options.len() as u32);
                            for (name, _, span) in &task.options {
                                for byte in name.bytes() {
                                    add(byte as u32);
                                }
                                add(span.col);
                            }
                        }
                    }
                    hash
                },
                f.fns.len(),
                f.tests.len(),
                f.launch.len(),
                f.components.len(),
                {
                    let mut hash = 0u32;
                    let mut add = |v| hash = hash.wrapping_mul(257).wrapping_add(v);
                    extensions(&mut add, &f);
                    properties(&mut add, &f.properties);
                    for component in &f.components {
                        for keep in &component.persist {
                            add(40);
                            for byte in keep.name.bytes() {
                                add(byte as u32);
                            }
                            add(keep.span.line);
                            add(keep.span.col);
                        }
                        for node in &component.view {
                            use contract_syntax::{MatchPattern, Node};
                            if let Node::Section { name, attrs, when, body, span } = node {
                                for v in [11, span.line, span.col, span.end_col] {
                                    add(v);
                                }
                                word(&mut add, name);
                                add(body.len() as u32);
                                optional_expr(&mut add, when.as_ref());
                                for attr in attrs {
                                    word(&mut add, &attr.name);
                                    optional_expr(&mut add, Some(&attr.value));
                                }
                            } else if let Node::Slot { name: Some(name), span } = node {
                                for v in [12, span.line, span.col, span.end_col] {
                                    add(v);
                                }
                                word(&mut add, name);
                            } else if let Node::Let { name, body, span, .. } = node {
                                add(9);
                                add(span.line);
                                add(span.col);
                                for byte in name.bytes() {
                                    add(byte as u32);
                                }
                                add(body.len() as u32);
                            } else if let Node::When { .. } = node {
                                let mut branch = node;
                                while let Node::When { then, otherwise, span, .. } = branch {
                                    add(3);
                                    add(span.line);
                                    add(then.len() as u32);
                                    add(otherwise.len() as u32);
                                    if otherwise.len() != 1 { break; }
                                    branch = &otherwise[0];
                                }
                            } else if let Node::Match { some, none, span, .. } = node {
                                add(5);
                                add(span.line);
                                for byte in some.0.bytes() {
                                    add(byte as u32);
                                }
                                add(some.1.len() as u32);
                                add(none.len() as u32);
                            } else if let Node::MatchArms { arms, span, .. } = node {
                                add(6);
                                add(span.line);
                                add(arms.len() as u32);
                                for arm in arms {
                                    add(arm.span.line);
                                    add(arm.span.col);
                                    add(arm.body.len() as u32);
                                    match &arm.pattern {
                                        MatchPattern::Variant { qualifier, variant, bindings } => {
                                            add(0);
                                            for byte in qualifier.as_deref().unwrap_or("").bytes().chain(variant.bytes()) {
                                                add(byte as u32);
                                            }
                                            add(bindings.len() as u32);
                                            for name in bindings {
                                                for byte in name.bytes() {
                                                    add(byte as u32);
                                                }
                                            }
                                        }
                                        MatchPattern::StrLits(names) => {
                                            add(1);
                                            add(names.len() as u32);
                                            for name in names {
                                                for byte in name.bytes() {
                                                    add(byte as u32);
                                                }
                                            }
                                        }
                                        MatchPattern::Wildcard => add(2),
                                    }
                                }
                            } else if let Node::Element {
                                tag, positional, attrs, children, ..
                            } = node {
                                add(tag.len() as u32);
                                for byte in tag.bytes() {
                                    add(byte as u32);
                                }
                                add(positional.len() as u32);
                                add(children.len() as u32);
                                add(attrs.len() as u32);
                                for attr in attrs {
                                    for byte in attr.name.bytes() {
                                        add(byte as u32);
                                    }
                                    add(attr.span.line);
                                    add(attr.span.col);
                                    add(attr.span.end_col);
                                    if matches!(attr.name.as_str(), "role" | "aria-level") {
                                        match &attr.value {
                                            contract_syntax::Expr::Str(value, _) => {
                                                for byte in value.bytes() {
                                                    add(byte as u32);
                                                }
                                            }
                                            contract_syntax::Expr::Number(value, _) => add((value.to_bits() >> 32) as u32),
                                            _ => {}
                                        }
                                    }
                                }
                            }
                        }
                    }
                    hash
                },
                {
                    use contract_syntax::{CollectionOp, Stmt};
                    let mut hash = 0u32;
                    let mut add = |v| hash = hash.wrapping_mul(257).wrapping_add(v);
                    for (key, write) in f.names.collection_writes() {
                        for s in [key, &write.action, &write.target_span, &write.op_span] {
                            for n in [s.line, s.col, s.end_col, s.source_id] {
                                add(n);
                            }
                        }
                        for byte in write.target.bytes() {
                            add(byte as u32);
                        }
                        add(match write.op {
                            CollectionOp::Add => 0,
                            CollectionOp::Put => 1,
                            CollectionOp::Set => 2,
                            CollectionOp::Remove => 3,
                        });
                        if let Some((name, span)) = &write.result {
                            add(span.col);
                            for byte in name.bytes() {
                                add(byte as u32);
                            }
                        }
                    }
                    for c in &f.components {
                        for action in &c.actions {
                            fn commands(body: &[Stmt], add: &mut impl FnMut(u32)) {
                                for stmt in body {
                                    match stmt {
                                        Stmt::Command { name, args, .. } => {
                                            for byte in name.bytes() {
                                                add(byte as u32);
                                            }
                                            add(args.len() as u32);
                                        }
                                        Stmt::If { then, otherwise, .. } => {
                                            commands(then, add);
                                            commands(otherwise, add);
                                        }
                                        Stmt::Match { some, none, .. } => {
                                            commands(&some.1, add);
                                            commands(none, add);
                                        }
                                        Stmt::MatchArms { arms, .. } => {
                                            for arm in arms {
                                                commands(&arm.body, add);
                                            }
                                        }
                                        _ => {}
                                    }
                                }
                            }
                            commands(&action.body, &mut add);
                        }
                    }
                    hash
                },
                {
                    use contract_syntax::{Expr, Node};
                    let mut hash = 0u32;
                    let mut add = |v| hash = hash.wrapping_mul(257).wrapping_add(v);
                    for decl in f.collections() {
                        for value in [&decl.name, &decl.shape, &decl.key, &decl.order] {
                            for byte in value.bytes() {
                                add(byte as u32);
                            }
                        }
                        add(decl.descending as u32);
                        add(decl.order_served as u32);
                        add(decl.partition.is_some() as u32);
                        add(decl.field_paths.len() as u32);
                        if let Some((key, _)) = &decl.second_key {
                            for byte in key.bytes() {
                                add(byte as u32);
                            }
                        }
                        if let Some(from) = &decl.served {
                            for byte in from.source.bytes() {
                                add(byte as u32);
                            }
                            add(from.arguments.len() as u32);
                        }
                        for path in &decl.field_paths {
                            for byte in path.field.bytes().chain(path.pointer.bytes()) {
                                add(byte as u32);
                            }
                        }
                    }
                    for at in f.names.collection_reads() {
                        add(at.line);
                        add(at.col);
                        add(at.end_col);
                    }
                    for c in &f.components {
                        for node in &c.view {
                            if let Node::Each { key, .. } = node {
                                let fields = match key {
                                    Expr::Call(word, fields, _) if word == "composite key" => {
                                        fields.as_slice()
                                    }
                                    _ => std::slice::from_ref(key),
                                };
                                for field in fields {
                                    if let Expr::Member(_, name, at) = field {
                                        for byte in name.bytes() {
                                            add(byte as u32);
                                        }
                                        add(at.col);
                                    }
                                }
                            }
                        }
                    }
                    hash
                },
                u8::from(contract_syntax::parse_source_partial_raw(src, 47).unwrap() == f),
                f.routes.as_ref().map_or(0, |t| t.rows.len()),
                f.routes.as_ref().map_or(0, |t| t
                    .redirects
                    .iter()
                    .fold(0u32, |v, r| v.wrapping_add(r.status))),
                f.routes.as_ref().map_or(0, |t| t.fields.len()),
                f.routes.as_ref().map_or(0, |t| t
                    .rows
                    .iter()
                    .map(|r| r.path_params.len()
                        + r.query_params.len()
                        + usize::from(r.guard.is_some()))
                    .sum::<usize>()),
                f.routes
                    .as_ref()
                    .map(|t| t
                        .rows
                        .iter()
                        .map(|r| r.pattern.as_str())
                        .collect::<String>())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "-".into()),
                f.components
                    .iter()
                    .flat_map(|c| &c.resources)
                    .fold(0u32, |hash, r| {
                        let flags = [
                            r.placeholder.is_some(),
                            r.each.is_some(),
                            r.pages.is_some(),
                            r.transient,
                            r.keep,
                            r.gate.is_some(),
                        ]
                        .into_iter()
                        .fold(0, |v, b| v * 2 + u32::from(b));
                        [
                            r.source.len() as u32,
                            r.args.len() as u32,
                            r.identity.map_or(0, |v| v as u32 + 1),
                            flags,
                        ]
                        .into_iter()
                        .fold(hash, |v, n| v.wrapping_mul(257).wrapping_add(n))
                    }),
                f.sources.len(),
                {
                    use contract_syntax::{SourceProfile, SourceWord};
                    let mut line = String::new();
                    for ep in &f.sources {
                        line.push(if ep.profile == SourceProfile::Shape {
                            '0'
                        } else {
                            '1'
                        });
                        for row in &ep.lines {
                            line.push_str(&row.key);
                            for word in &row.words {
                                let (kind, value) = match word {
                                    SourceWord::Bare(v) => ('0', v),
                                    SourceWord::Quoted(v) => ('1', v),
                                    SourceWord::Number(v) => ('2', v),
                                };
                                line.push(kind);
                                line.push_str(value);
                            }
                        }
                    }
                    if line.is_empty() {
                        line.push('-');
                    }
                    line.replace('\n', "\\n")
                }
            ),
            Err(e) => {
                let s = e.span;
                println!(
                    "1 {} {} {} {} {} {}",
                    s.line,
                    s.col,
                    s.end_col,
                    s.source_id,
                    e.id,
                    e.message.replace('\n', "\\n")
                );
            }
        }
    }
}
