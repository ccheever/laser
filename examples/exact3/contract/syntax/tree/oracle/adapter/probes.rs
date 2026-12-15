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
        assert_eq!(
            unsupported_input_type(&Expr::Str("RESET".into(), p)),
            Some("RESET")
        );
        for &form in CollectionForm::ALL {
            assert!(!form.word().is_empty());
            assert!(!form.example().is_empty());
            assert!(form.tail().len() <= 2);
        }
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
        let _ = f.names.expression(&e);
        let _ = f.names.name(p);
        f.remap_source_id(3);
        assert!(f.unknown_component_message("Z").contains("App"));
        let c = &mut f.components[0];
        assert!(!c.persists("x"));
        assert!(c.missing_props_message(&[]).contains("needs"));
        let Node::Element { attrs, .. } = &mut c.view[0] else {
            panic!()
        };
        attrs.push(Attr {
            name: "test".into(),
            value: e,
            span: p,
            written: true,
        });
        let a = f.authored_attributes().last().unwrap();
        assert_eq!(a.attribute().name, "test");
        assert!(a.condition_range().is_none());
        let _ = f.components[0].view[0].span();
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
        assert_eq!(t.span(), p);
        let s = Stmt::More {
            target: "x".into(),
            span: p,
        }
        .rename_resource(|_| "y".into());
        assert_eq!(s.span(), p);
        let action = Action {
            name: "a".into(),
            params: vec![],
            requires: vec![],
            body: vec![s],
            span: p,
        };
        assert!(action.effects().is_empty());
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
    fn last_parent_id() {
        let last = u32::MAX as usize;
        assert_eq!(crate::tree_transfer::check_parent_width(last), last);
    }

    #[test]
    #[should_panic(expected = "parent index exceeds u32")]
    fn oversized_parent_id() {
        crate::tree_transfer::check_parent_width(u32::MAX as usize + 1);
    }
}
