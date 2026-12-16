// Document projections for declarations stored outside the File lists.
use super::{derive_calls, number, optional_expr, properties, word};

pub(super) fn extensions(add: &mut impl FnMut(u32), file: &contract_syntax::File) {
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
    for scenario in file.assert_scenarios() {
        add(96);
        add(scenario.span.line);
        word(add, &scenario.component);
        add(scenario.args.len() as u32);
        for attr in &scenario.args {
            word(add, &attr.name);
            optional_expr(add, Some(&attr.value));
        }
        add(scenario.steps.len() as u32);
        for step in &scenario.steps {
            use contract_syntax::AssertStep;
            match step {
                AssertStep::Do { action, args, span } => {
                    add(0);
                    add(span.line);
                    add(span.col);
                    word(add, action);
                    add(args.len() as u32);
                    for arg in args {
                        optional_expr(add, Some(arg));
                    }
                }
                AssertStep::Expect { lhs, rhs, span } => {
                    add(1);
                    add(span.line);
                    add(span.col);
                    optional_expr(add, Some(lhs));
                    optional_expr(add, rhs.as_ref());
                }
            }
        }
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
