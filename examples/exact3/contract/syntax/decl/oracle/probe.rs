/// Observe one declaration production, including the cursor and ordered side effects.
pub fn observe(entry: &str, src: &str, mode: u32) -> String {
    use std::fmt::Write;
    let tokens = Lexer::tokenize_recovering(src, Span::point(1, 1)).0;
    let mut p = Parser::for_file(tokens, src);
    p.recover = mode & 1 != 0;
    let at = p.peek().span;
    let mut answer = match entry {
        "component" => format!("{:?}", p.component()),
        "members_block" => format!("{:?}", p.members_block()),
        "params_section" => format!("{:?}", p.params_section()),
        "mutation" => format!("{:?}", p.mutation()),
        "resource" => format!("{:?}", p.resource()),
        "task" => format!("{:?}", p.task()),
        "sequence" => format!("{:?}", p.sequence()),
        "type_expr" => format!("{:?}", p.type_expr()),
        "source_decl" => format!("{:?}", p.source_decl()),
        "routes_decl" => format!("{:?}", p.routes_decl()),
        "property_decl" => format!("{:?}", p.property_decl()),
        "requires_clause" => format!("{:?}", p.requires_clause()),
        "action_body" => format!("{:?}", p.action_body(at)),
        "tool" => {
            let mut c = Component::default();
            format!("{:?}", (p.tool(&mut c), c.tools, c.derives))
        }
        "collection" => format!("{:?}", p.collection(collections::ORDER_DIRECTIONS)),
        "collection_write" => format!("{:?}", p.collection_write(at)),
        "at_write" => return p.at_write().to_string(),
        "implicit_collection_key" => {
            let TokenKind::Ident(name) = p.peek_kind() else {
                unreachable!()
            };
            let receiver = Expr::Ident(name.clone(), at);
            format!("{:?}", p.implicit_collection_key(&receiver, "item", at))
        }
        "view_write_error" => {
            p.pos = 3;
            let error = SyntaxError {
                id: if mode & 4 == 0 { "syntax-method-call" } else { "other" },
                span: at,
                message: "test".into(),
            };
            format!("{:?}", p.view_write_error(error, Some(("write", at)), 0, mode & 2 == 0))
        }
        "clause_ahead" => {
            let mut open = mode & 1 != 0;
            if p.at_ident("prefix") {
                p.next();
            }
            return format!("{:?}", (p.clause_ahead("queue", &mut open), open, p.pos));
        }
        _ => panic!("{entry}"),
    };
    write!(
        answer,
        " {:?}",
        (
            p.pos,
            p.in_block,
            p.names.collections,
            p.hidden,
            p.retired,
            p.recovered,
            p.edits.iter().map(crate::migrate::observe_edit).collect::<Vec<_>>(),
            p.names.names,
            p.names.extents,
            p.expression_ranges
        )
    )
    .unwrap();
    answer
}
