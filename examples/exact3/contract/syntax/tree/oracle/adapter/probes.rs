#[cfg(test)]
mod tree_probe {
    use super::*;
    use crate::{VisitSpans, parse, part, state};

    #[test]
    fn vocabulary_and_controls() {
        assert_eq!(
            part::part_attr("::placeholder", "color"),
            part::PLACEHOLDER_COLOR
        );
        assert_eq!(
            state::state_of(&state::state_attr(":hover", "x")),
            Some(("hover", "x"))
        );
        assert!(one_spelling_edit(b"abc", b"acb"));
        assert_eq!(suggestion("P", ["p"]), Some("p"));
        let p = Span::point(1, 1);
        assert!(is_scroll_document(
            "scroll",
            &Expr::Ident("document".into(), p)
        ));
        assert!(is_input_multiple(
            "input",
            &Expr::Ident("multiple".into(), p)
        ));
        assert!(is_input_switch("input", &Expr::Ident("switch".into(), p)));
        assert_eq!(input_control("select", &[]), Some("select"));
        assert_eq!(payload_control("textarea", &[]), Some("field"));
        assert!(edits_text(Some("field")));
        assert!(text_input_type(&Expr::Str("text".into(), p)));
        assert!(unsupported_input_type(&Expr::Str("text".into(), p)).is_none());
        assert_eq!(
            OutcomeVariant::from_name("Idle"),
            Some(OutcomeVariant::Idle)
        );
        assert_eq!(OutcomeVariant::from_name("IDLE"), None);
        assert_eq!(
            unsupported_input_type(&Expr::Str("RESET".into(), p)),
            Some("RESET")
        );
        for &form in CollectionForm::ALL {
            assert!(!form.word().is_empty());
            assert!(!form.example().is_empty());
            assert!(form.tail().len() <= 2);
        }
        let collection = CollectionDecl {
            name: "rows".into(),
            shape: "Row".into(),
            shape_span: p,
            key: "id".into(),
            key_kw_span: p,
            second_key: Some(("other".into(), p)),
            order: "".into(),
            descending: false,
            order_served: false,
            order_span: p,
            span: p,
            origin_span: p,
            served: None,
            partition: None,
            key_span: p,
            field_paths: vec![],
        };
        assert_eq!(collection.forms(), vec![CollectionForm::CompositeKey]);
        let f = SourceForm::Paged;
        assert_eq!(f.word(), "next");
        assert!(f.example().contains("next"));
        SourceWord::Bare("x".into()).visit_spans(&mut |_| panic!("unexpected site"));
        assert_eq!(
            OutcomeVariant::from_name(OutcomeVariant::Ok.as_str()),
            Some(OutcomeVariant::Ok)
        );
        assert!(MatchPattern::Wildcard.bindings().is_empty());
        assert_eq!(MatchPattern::Wildcard.variant_name(), None);
        let m = MatchPattern::Variant {
            qualifier: None,
            variant: "Hit".into(),
            bindings: vec!["x".into()],
        };
        assert_eq!(m.variant_name(), Some("Hit"));
        assert_eq!(m.bindings(), ["x"]);
        assert_eq!(
            RefinementTarget::FnRet { func: "f".into() }.describe(),
            "fn f() return"
        );
    }

    #[test]
    fn document() {
        let p = Span::point(1, 1);
        let mut f = parse("component App:\n  view:\n    text \"hi\"\n").unwrap();
        let mut e = Expr::None(p);
        e.mark_expression(NonZeroU32::new(1).unwrap());
        assert_eq!(e.expression_id().unwrap().get(), 1);
        assert_eq!(e.span(), p);
        let end = Span::point(1, 9);
        f.names.expressions.0.insert(p.source_id, vec![(p, end)]);
        assert_eq!(f.names.expression(&e), Some((p, end)));
        let key = Span::at(1, 2, 5, 1);
        let other = Span::at(1, 2, 5, 0);
        f.names.names.insert(key, end);
        assert_eq!(f.names.name(other), other);
        assert_eq!(f.names.name(key), end);
        let Node::Element { span, .. } = &f.components[0].view[0] else {
            panic!()
        };
        let mut expected = *span;
        assert_eq!(f.components[0].view[0].span(), expected);
        f.remap_source_id(3);
        expected.source_id = 3;
        assert_eq!(f.components[0].view[0].span(), expected);
        assert_eq!(f.components[0].span.source_id, 3);
        f.names.expressions.0.insert(p.source_id, vec![(p, end)]);
        assert!(f.unknown_component_message("Z").contains("App"));
        let c = &mut f.components[0];
        assert!(!c.persists("x"));
        c.persist.push(Persist {
            name: "x".into(),
            span: p,
        });
        assert!(c.persists("x"));
        assert!(c.missing_props_message(&[]).contains("needs"));
        let Node::Element { attrs, .. } = &mut c.view[0] else {
            panic!()
        };
        attrs.push(Attr {
            name: "test".into(),
            value: e.clone(),
            span: p,
            written: true,
        });
        let a = f.authored_attributes().last().unwrap();
        assert_eq!(a.attribute().name, "test");
        assert!(a.condition_range().is_none());
        let Node::Element { attrs, .. } = &mut f.components[0].view[0] else {
            panic!()
        };
        attrs.last_mut().unwrap().value = Expr::Ternary(
            Box::new(e),
            Box::new(Expr::None(p)),
            Box::new(Expr::None(p)),
            p,
        );
        assert_eq!(
            f.authored_attributes().last().unwrap().condition_range(),
            Some((p, end))
        );
        assert_eq!(
            UseName {
                name: "x".into(),
                alias: None,
                span: p
            }
            .local(),
            "x"
        );
        assert_eq!(IdCarrier::Number.to_string(), "number");
        let t = TypeExpr::Infer(p);
        assert!(!t.contains_enum());
        let choices = TypeExpr::Enum(vec!["A".into()], end);
        assert!(choices.contains_enum());
        assert_eq!(choices.span(), end);
        assert_eq!(Expr::Str("abc".into(), end).span(), end);
        assert_eq!(
            UseName {
                name: "x".into(),
                alias: Some("y".into()),
                span: p
            }
            .local(),
            "y"
        );
        assert_eq!(t.span(), p);
        let s = Stmt::More {
            target: "x".into(),
            span: p,
        }
        .rename_resource(|_| "y".into());
        assert_eq!(s.span(), p);
        assert!(matches!(&s,Stmt::More{target,..} if target=="y"));
        let mut action = Action {
            name: "a".into(),
            params: vec![],
            requires: vec![],
            body: vec![s],
            span: p,
        };
        assert!(action.effects().is_empty());
        action.body.push(Stmt::Call {
            action: "go".into(),
            args: vec![],
            body: vec![Stmt::Send {
                target: "save".into(),
                source: "api".into(),
                args: vec![],
                span: p,
            }],
            authored: 1usize << 32,
            curried: usize::MAX,
            binding: None,
            span: end,
        });
        assert_eq!(
            action.effects(),
            vec![Effect {
                target: "save",
                span: p,
                send: true,
                call: Some(("go", end))
            }]
        );
        f.names.vnext_mut().holes.push(p);
        let mut next = NameSpans::default();
        next.vnext_mut().holes.push(p);
        next.collections = Some(Box::default());
        f.names.extend(next).unwrap();
        assert!(f.names.vnext().is_some());
        assert_eq!(f.typed_holes(), &[p, p]);
        assert!(f.asserts().is_empty() && f.assert_scenarios().is_empty());
        assert!(f.app_decl().is_none() && f.previews().is_empty() && f.data_decls().is_empty());
        assert!(f.prop_default("a", "b").is_none() && f.route_static_pages("a").is_none());
        assert!(f.collections().is_empty() && f.names.collection_reads().is_empty());
        assert!(f.names.collection_writes().next().is_none());
        let v = f.names.vnext_mut();
        v.asserts.push(AssertDecl {
            lhs: Expr::Bool(true, p),
            rhs: None,
            span: p,
        });
        v.assert_scenarios.push(AssertScenarioDecl {
            component: "A".into(),
            args: vec![],
            steps: vec![],
            span: end,
        });
        v.previews.push(PreviewDecl {
            name: "Demo".into(),
            options: vec![],
            provides: vec![],
            body: vec![],
            span: end,
        });
        v.app = Some(AppDecl {
            root: "App".into(),
            capabilities: vec![],
            span: p,
        });
        v.data_decls.push(DataDecl {
            name: "items".into(),
            ty: TypeExpr::Infer(p),
            path: "".into(),
            inline_expr: Some(Expr::None(p)),
            span: p,
            path_span: end,
            loaded: None,
        });
        for name in ["a", "a0", "c", "é"] {
            v.prop_defaults
                .insert((name.into(), "x".into()), Expr::Str(name.into(), p));
            v.route_static_pages.insert(name.into(), vec![name.into()]);
        }
        let expected = v.clone();
        assert_eq!(f.asserts(), expected.asserts);
        assert_eq!(f.assert_scenarios(), expected.assert_scenarios);
        assert_eq!(f.previews(), expected.previews);
        assert_eq!(f.app_decl(), expected.app.as_ref());
        assert_eq!(f.data_decls(), expected.data_decls);
        for name in ["a", "a0", "b", "c", "é", "z", ""] {
            assert_eq!(
                f.prop_default(name, "x"),
                expected.prop_defaults.get(&(name.into(), "x".into()))
            );
            assert_eq!(
                f.route_static_pages(name),
                expected.route_static_pages.get(name).map(Vec::as_slice)
            );
        }
        f.names.clear_vnext();
        assert!(f.vnext().is_none());
    }

    #[test]
    #[should_panic(expected = "the parser emits authored expressions")]
    fn refuse_compiler_expression() {
        let p = Span::point(1, 1);
        Expr::Typed(Box::new(Expr::None(p)), TypeExpr::Infer(p), p)
            .mark_expression(NonZeroU32::new(1).unwrap());
    }

    #[test]
    fn iterator_observations() {
        let n = std::cell::Cell::new(0);
        let words = ["Foo", "FOO", "fo"]
            .into_iter()
            .inspect(|_| n.set(n.get() + 1));
        assert_eq!(suggestion("foo", words), None);
        assert_eq!(n.get(), 2);
        n.set(0);
        let words = ["a", "b", "c"].into_iter().inspect(|_| n.set(n.get() + 1));
        assert_eq!(suggestion("z", words), None);
        assert_eq!(n.get(), 5);
        let a = "ABC".to_owned();
        let b = a.clone();
        assert!(std::ptr::eq(
            suggestion("abc", [a.as_str(), b.as_str()]).unwrap(),
            b.as_str()
        ));
    }

    #[test]
    fn source_conflict_order() {
        let mut a = NameSpans::default();
        let mut b = NameSpans::default();
        for id in [0, 1, 257, 65536, u32::MAX] {
            a.expressions.0.insert(id, vec![]);
        }
        for id in [10, 1, u32::MAX, 0, 65537] {
            b.expressions.0.insert(id, vec![]);
        }
        let saved = a.clone();
        let expected = *b
            .expressions
            .0
            .keys()
            .find(|k| a.expressions.0.contains_key(k))
            .unwrap();
        assert_eq!(a.extend(b), Err(expected));
        assert_eq!(a, saved);
    }
}
