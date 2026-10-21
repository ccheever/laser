use super::syntax_tests::roundtrip;
use super::*;

fn parse(source: &str) -> File {
    let mut diagnostics = Diagnostics::new();
    let (file, _) = parse_file(FileId(0), source, 10, &mut diagnostics);
    assert!(!diagnostics.has_errors(), "{source}\n{diagnostics:?}");
    file
}

#[test]
fn composition_surface_and_planned_prelude_roundtrip() {
    roundtrip(include_str!("../../tests/fixtures/composition.lsr"));
}

#[test]
fn read_modes_and_origins_have_explicit_ast_nodes() {
    let source = "fn inspect(read self, read graph: Graph, read: i53) -> []u8 @self todo";
    let file = parse(source);
    let ItemKind::Fn(f) = &file.items[0].kind else {
        panic!()
    };
    assert_eq!(f.self_param.as_ref().unwrap().mode, ParamMode::Read);
    assert_eq!(f.params[0].mode, ParamMode::Read);
    assert_eq!(f.params[1].mode, ParamMode::Default);
    let TypeKind::At { inner, name } = &f.ret.as_ref().unwrap().kind else {
        panic!()
    };
    assert_eq!(name.name, "self");
    assert!(matches!(inner.kind, TypeKind::View { .. }));
    roundtrip(source);
    for result in [
        "[]mut u8 @p",
        "[]u8 @p",
        "[4]u8 @r",
        "T @r",
        "[](u8 @r)",
        "T @unknown",
    ] {
        roundtrip(&format!("fn f(p: Buffer, r: Region) -> {result} todo"));
    }
}

#[test]
fn function_types_keep_modes_bounds_and_declaration_effects_separate() {
    let source = "fn f(cb: fn(read Graph, inout State, own bytes, Row) -> []u8 @p ! {io} uses clock, net, value: i53) -> (fn() uses {}) ! {alloc} uses console todo";
    let file = parse(source);
    let ItemKind::Fn(f) = &file.items[0].kind else {
        panic!()
    };
    let TypeKind::Fn {
        params,
        param_modes,
        effects,
        uses,
        ..
    } = &f.params[0].ty.kind
    else {
        panic!()
    };
    assert_eq!(params.len(), 4);
    assert_eq!(
        param_modes,
        &[
            ParamMode::Read,
            ParamMode::Inout,
            ParamMode::Own,
            ParamMode::Default
        ]
    );
    assert_eq!(effects.as_ref().unwrap().effects[0].name, "io");
    assert_eq!(
        uses.as_ref()
            .unwrap()
            .iter()
            .map(|i| i.name.as_str())
            .collect::<Vec<_>>(),
        ["clock", "net"]
    );
    assert_eq!(f.effects.as_ref().unwrap().effects[0].name, "alloc");
    assert_eq!(f.uses[0].name, "console");
    assert!(
        matches!(&f.ret.as_ref().unwrap().kind, TypeKind::Fn { uses: Some(caps), .. } if caps.is_empty())
    );
    roundtrip(source);
    for source in [
        "type T = (fn() uses clock, net)",
        "type T = ((fn() uses clock), Net)",
        "type T = Pair<(fn() uses clock), Net>",
        "type T = fn((fn() uses clock), Net)",
        "fn f() -> fn() uses clock todo",
        "fn f(cb: fn() uses clock, read next: Graph, own last: Net) todo",
    ] {
        roundtrip(source);
    }
}

#[test]
fn selections_keep_source_paths_targets_and_entry_spans() {
    let source = "pub frozen type Card<T> = model.Article<T>.{ title, count: favorites, author: UserCard }\npub value type Edit = model.Article.patch { title, body }";
    let file = parse(source);
    let ItemKind::Type(t) = &file.items[0].kind else {
        panic!()
    };
    let TypeDef::Projection {
        source: path,
        fields,
    } = &t.def
    else {
        panic!()
    };
    assert_eq!(path.segments.len(), 2);
    assert_eq!(path.segments[1].args.len(), 1);
    assert_eq!(fields[1].name.name, "count");
    assert_eq!(fields[1].target.as_ref().unwrap().name, "favorites");
    assert_eq!(fields[2].target.as_ref().unwrap().name, "UserCard");
    assert_eq!(
        &source[fields[1].span.start as usize..fields[1].span.end as usize],
        "count: favorites"
    );
    assert_ne!(fields[1].id, NodeId::DUMMY);
    assert!(
        matches!(&file.items[1].kind, ItemKind::Type(TypeDecl { def: TypeDef::Patch { fields, .. }, .. }) if fields.len() == 2)
    );
    roundtrip(source);
}

#[test]
fn new_type_suffixes_roundtrip_in_nested_positions() {
    for ty in [
        "fn() uses clock, net",
        "fn() uses {}",
        "fn() uses clock, console",
        "async fn(read Graph) -> (fn(inout T) ! {io} uses net) ! {alloc} uses clock",
        "[]u8 @self",
        "[](u8 @r)",
        "[4]u8 @r",
        "(fn() uses clock) @p",
        "fn() -> []u8 @p ! {io} uses net",
    ] {
        for source in [
            format!("type T = {ty}"),
            format!("type T = (({ty}), Other)"),
            format!("type T = Wrapper<({ty}), Other>"),
            format!("type T = fn(inout ({ty}), Other)"),
            format!("type T = []({ty})"),
            format!("fn f() -> ({ty}) ! {{alloc}} uses console todo"),
        ] {
            roundtrip(&source);
        }
    }
    for source in [
        "pub value type Empty = A.{}",
        "pub frozen type Empty = A.patch {}",
        "value type B<T> = model.A<List<T>>.{ f, g: h, }",
        "value type B = A.\n{\nf\ng: h\n}",
        "value type B = A.patch\n{\nf\ng\n}",
        "fn read(read: T) -> T { read }",
        "impl T { fn read(self) {} }",
        "fn f(x: T) { x.read() }",
        "type T = { read: i53, patch: i53 }",
    ] {
        roundtrip(source);
    }
}

#[test]
fn computed_shapes_report_the_repair_and_recover_independent_items() {
    let source = "value type Bad = Article.{ count: favorites + 1 }\nfn good() {}\nfrozen type Bad2 = Article.{ count: favorites() }\nfn last() {}";
    let mut diagnostics = Diagnostics::new();
    let (file, _) = parse_file(FileId(0), source, 0, &mut diagnostics);
    assert_eq!(diagnostics.error_count(), 2, "{diagnostics:?}");
    for d in diagnostics.items {
        assert_eq!(d.code, "E_UNEXPECTED_TOKEN");
        assert_eq!(
            d.no_rewrite_reason.as_deref(),
            Some("a computed shape is a hand-written record")
        );
    }
    assert_eq!(
        file.items
            .iter()
            .map(|i| i.name().unwrap().name.as_str())
            .collect::<Vec<_>>(),
        ["good", "last"]
    );
}

#[test]
fn modes_bounds_and_selections_are_not_general_type_or_expression_sugar() {
    for source in [
        "fn bad() { read graph: Graph }",
        "read fn bad() {}",
        "type Bad = read Graph",
        "fn bad(read own x: Graph) {}",
        "type Bad = fn(inout read Graph)",
        "type Bad = i53 uses clock",
        "type Bad = fn() uses {clock}",
        "fn bad(cb: fn() uses) {}",
        "fn bad(p: Buffer) -> []u8 @ ! {} todo",
        "type Bad = A.{ name: }",
        "type Bad = A.patch { name: other }",
        "type Bad = A.{ nested: foo.bar }",
        "type Bad = Wrapper<A.{ field }>",
        "fn bad() { A.{ field } }",
    ] {
        let mut diagnostics = Diagnostics::new();
        let (file, _) = parse_file(
            FileId(0),
            &format!("{source}\nfn after() {{}}"),
            0,
            &mut diagnostics,
        );
        assert!(diagnostics.has_errors(), "accepted {source}");
        assert_eq!(
            file.items.last().unwrap().name().unwrap().name,
            "after",
            "{source}"
        );
    }
    let mut diagnostics = Diagnostics::new();
    parse_file(FileId(0), "fn bad() -> T @", 0, &mut diagnostics);
    assert_eq!(diagnostics.items[0].code, "E_UNEXPECTED_EOF");
}

#[test]
fn patch_in_an_expression_is_an_ordinary_record_path() {
    // `patch` remains an identifier; this constructs a type named `A.patch`.
    // It never generates a patch type or shapes an `A` value in an expression.
    let file = parse("const x = A.patch { field }");
    let ItemKind::Const(c) = &file.items[0].kind else {
        panic!()
    };
    let ExprKind::Record { path, .. } = &c.value.kind else {
        panic!()
    };
    assert_eq!(path.segments[1].name.name, "patch");
}

#[test]
fn patch_paths_remain_ordinary_in_impls_and_record_patterns() {
    for source in [
        "impl model.patch { fn inspect(self) {} }",
        "fn f(x: T) { match x { model.patch { field } => field } }",
        "fn f(x: T) { let model.patch { field } = x }",
        "value type Edit = model.patch.patch { field }",
        "value type Card = model.patch.{ field }",
    ] {
        roundtrip(source);
    }
}

#[test]
fn contextual_read_preserves_type_names_and_mode_prefixes() {
    for ty in [
        "read<i53>",
        "read.Inner",
        "read @r",
        "read where true",
        "read as newtype",
        "read",
        "read read<i53>",
        "read Graph",
        "read fn()",
        "read async fn()",
        "read []u8",
        "read (Graph, Graph)",
    ] {
        roundtrip(&format!("type T = fn({ty})"));
    }
    roundtrip("value type read<T> = { value: T }\ntype F = fn((read<i53>))");
    roundtrip("fn read(read: read<i53>, read value: read.Inner) todo");
    let mut diagnostics = Diagnostics::new();
    let (file, _) = parse_file(FileId(0), "type T = fn(read::Inner)", 0, &mut diagnostics);
    assert_eq!(diagnostics.items.len(), 1, "{diagnostics:?}");
    assert_eq!(diagnostics.items[0].divergence, Some("D002"));
    let ItemKind::Type(TypeDecl {
        def: TypeDef::Alias(ty),
        ..
    }) = &file.items[0].kind
    else {
        panic!()
    };
    assert!(
        matches!(&ty.kind, TypeKind::Fn { param_modes, .. } if param_modes == &[ParamMode::Default])
    );
}

#[test]
fn authority_bounds_end_before_complete_parameter_declarations() {
    for name in ["value", "Self", "next", "read"] {
        for mode in ["", "read ", "own ", "inout "] {
            roundtrip(&format!(
                "fn f(cb: (fn() uses clock), {mode}{name}: Graph) todo"
            ));
        }
    }
    roundtrip("fn f(cb: fn() uses clock, read: Graph) todo");
}

#[test]
fn enum_payload_fields_preserve_bounded_callbacks() {
    let source = "enum E { V((fn() uses clock), i53) }";
    roundtrip(source);
    let formatted = crate::print_file(&parse(source));
    let file = parse(&formatted);
    let ItemKind::Enum(e) = &file.items[0].kind else {
        panic!()
    };
    let VariantPayload::Tuple(fields) = &e.variants[0].payload else {
        panic!()
    };
    assert_eq!(fields.len(), 2, "{formatted}");
    assert!(matches!(&fields[0].kind, TypeKind::Fn { uses: Some(caps), .. } if caps.len() == 1));
    assert!(matches!(&fields[1].kind, TypeKind::Path(p) if p.segments[0].name.name == "i53"));
}

#[test]
fn uses_bounds_do_not_swallow_unnamed_type_list_elements() {
    for ty in [
        "Pair<fn() uses clock, Net>",
        "(fn() uses clock, Net)",
        "fn(fn() uses clock, Net)",
    ] {
        let source = format!("type T = {ty}");
        let file = parse(&source);
        let ItemKind::Type(TypeDecl {
            def: TypeDef::Alias(ty),
            ..
        }) = &file.items[0].kind
        else {
            panic!()
        };
        let types = match &ty.kind {
            TypeKind::Path(p) => &p.segments[0].args,
            TypeKind::Tuple(types) | TypeKind::Fn { params: types, .. } => types,
            _ => panic!(),
        };
        assert_eq!(types.len(), 2, "{source}: {types:?}");
        assert!(matches!(&types[0].kind, TypeKind::Fn { uses: Some(caps), .. } if caps.len() == 1));
        roundtrip(&source);
    }
    for source in [
        "type T = Pair<(fn() uses clock, net), Net>",
        "type T = fn((fn() uses clock, net), Net)",
        "enum E { V(fn() uses clock, Net) }",
    ] {
        roundtrip(source);
    }
}

#[test]
fn function_authority_bounds_diagnose_non_capability_names() {
    for source in ["type T = fn() uses Net", "type T = fn() uses clock, bogus"] {
        let mut diagnostics = Diagnostics::new();
        parse_file(FileId(0), source, 0, &mut diagnostics);
        assert!(
            diagnostics
                .items
                .iter()
                .any(|d| d.code == "E_UNRESOLVED_NAME" && d.message.contains("unknown capability")),
            "{source}: {diagnostics:?}"
        );
    }
}

#[test]
fn composition_nodes_participate_in_identity_traversal() {
    let mut file = parse(include_str!("../../tests/fixtures/composition.lsr"));
    let mut ids = Vec::new();
    nodes::file(&mut file, &mut |id| ids.push(id.0));
    assert_eq!(ids, (10..10 + ids.len() as u32).collect::<Vec<_>>());
    assert!(crate::assign_ids(&mut file, "composition.lsr") > 0);
    assert_eq!(crate::assign_ids(&mut file, "composition.lsr"), 0);
    assert!(crate::duplicate_ids(&file).is_empty());
    let mut ids = std::collections::BTreeSet::new();
    nodes::file(&mut file, &mut |id| assert!(ids.insert(id.0)));
}
