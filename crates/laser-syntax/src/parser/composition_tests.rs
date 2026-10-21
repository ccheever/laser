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
