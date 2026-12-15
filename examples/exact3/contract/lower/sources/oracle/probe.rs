// Additional calls through the same crate after both unchanged suites.
use contract_lower::{CaptureSites, Profile};

fn plan(input: &str) -> (exact_plan::Plan, contract_lower::Sites) {
    let file = contract_syntax::parse(input).unwrap();
    lower_file(&file)
}
fn lower_file(file: &contract_syntax::File) -> (exact_plan::Plan, contract_lower::Sites) {
    let checked =
        contract_types::check_all(&file, true, contract_lower::tags::style, None).unwrap();
    let analysis = contract_analyze::check(&checked).unwrap();
    let (plan, sites) = contract_lower::lower_all(
        &checked,
        &analysis,
        None,
        CaptureSites::Publication { omissions: false },
        Profile::Web,
        None,
    )
    .unwrap();
    (plan, sites.unwrap())
}

#[test]
fn timer() {
    let (p, _) = plan(include_str!(
        "../../../explore-engine/tests/ordering/timer.contract"
    ));
    assert_eq!(p.timers.len(), 1);
}

#[test]
fn pages() {
    let (p, _) = plan(FEED);
    assert_eq!(p.resource_pages[0].max_pages, 3);
}

#[test]
fn surfaces() {
    let (_, sites) = plan(include_str!(
        "../../cli/tests/fixtures/surface-signature.contract"
    ));
    let signatures = sites.surface_signatures.unwrap();
    assert_eq!(signatures.len(), 2);
    assert_eq!(signatures.values().map(Vec::len).sum::<usize>(), 5);
}

#[test]
fn sequence() {
    let (plan, _) = plan(
        "component App:\n  state ready = true\n  sequence melody when ready:\n    play([], bpm=120)\n  view:\n    text \"ok\"\n",
    );
    assert_eq!(plan.sequences.len(), 1);
    assert!(plan.sequences[0].gated && !plan.sequences[0].keyed);
}

#[test]
fn headers_and_commands() {
    let file = contract_syntax::parse("source products() -> string:\n  url \"https://products.example/items\"\n  header \"X-Key\" \"{secret:key}\"\ncomponent App:\n  view:\n    text \"ok\"\n").unwrap();
    let decl = &file.sources[0];
    assert_eq!(
        contract_lower::header_secrets(decl).collect::<Vec<_>>(),
        vec![("key", decl.lines[1].span)]
    );
    let body = [contract_syntax::Stmt::Command {
        name: "products".into(),
        args: vec![],
        span: decl.span,
    }];
    assert_eq!(
        contract_lower::send_using(&body, "products", true),
        Some(decl.span)
    );
    assert_eq!(contract_lower::send_using(&body, "products", false), None);
}

#[test]
fn literal_query() {
    let (p, _) = plan(
        r#"type Item = {
  id: string,
}

api g:
  url "https://api.example/graphql"
  method "POST"
  body json
  source readGql(query: string) -> Item:
    pointer "/data"

fn q() -> string = "query Q { item { id } }"

component App:
  resource item = g.readGql(q()) else empty() keep
  view:
    text "ok"
"#,
    );
    assert!(p.resources[0].keep);
}

fn module_file() -> contract_syntax::File {
    use contract_syntax::{ModuleDecl, ModuleKind};
    let mut file = contract_syntax::parse("component App:\n  view:\n    text \"ok\"\n").unwrap();
    file.modules.push(ModuleDecl {
        name: "ping".into(),
        declared: "ping".into(),
        package: "pkg".into(),
        extension: "ext".into(),
        kind: ModuleKind::Send,
        options: vec![],
        words: vec![],
        answers: None,
        args: vec![],
        raised: String::new(),
        hold: 0,
        budget: 0,
        handler: None,
        live: false,
        request: String::new(),
        sync: None,
        data_only: true,
        imported: false,
        view_only: false,
        substitute: r#"{"effect":true}"#.into(),
        span: file.components[0].span,
    });
    file
}
#[test]
fn module_effect() {
    let (p, _) = lower_file(&module_file());
    assert_eq!(p.modules.len(), 1);
    assert_eq!(p.str(p.modules[0].substitute), r#"{"effect":true}"#);
}

fn refusal(
    file: &contract_syntax::File,
    edit: impl FnOnce(&mut contract_types::Checked<'_>),
    id: &str,
) {
    let mut checked =
        contract_types::check_all(file, true, contract_lower::tags::style, None).unwrap();
    let analysis = contract_analyze::check(&checked).unwrap();
    edit(&mut checked);
    let errors = contract_lower::lower_all(
        &checked,
        &analysis,
        None,
        CaptureSites::Publication { omissions: false },
        Profile::Web,
        None,
    )
    .err()
    .unwrap();
    println!("probe-error {:?}", errors[0]);
    assert_eq!(errors[0].id, id);
    assert!(!errors[0].message.is_empty());
}

#[test]
fn invalid_timer() {
    let s = include_str!("../../../explore-engine/tests/ordering/timer.contract")
        .replace("after(5,", "after(0,");
    refusal(
        &contract_syntax::parse(&s).unwrap(),
        |_| {},
        "lower-timer-interval",
    );
}

#[test]
fn bad_keep() {
    let s = "component App:\n  resource r = read() as shape string else empty() keep\n  view:\n    text \"ok\"\n";
    refusal(
        &contract_syntax::parse(s).unwrap(),
        |_| {},
        "lower-resource-keep",
    );
}

#[test]
fn missing_tool_action() {
    use contract_syntax::tool::{Consequence, Tool};
    let mut file = contract_syntax::parse("component App:\n  view:\n    text \"ok\"\n").unwrap();
    let span = file.components[0].span;
    file.components[0].tools.push(Tool {
        name: "inspect".into(),
        consequence: Consequence::Reads,
        additive: false,
        idempotent: false,
        closed: false,
        description: "test".into(),
        action: ("missing".into(), span),
        returns: None,
        fails: None,
        available: None,
        span,
    });
    refusal(&file, |_| {}, "tool-action");
}

#[test]
fn duplicate_scheme() {
    let mut file = module_file();
    file.modules[0].substitute = r#"{"images":{"scheme":"photo"}}"#.into();
    let mut other = file.modules[0].clone();
    other.name = "pong".into();
    other.declared = "pong".into();
    other.package = "other".into();
    file.modules.push(other);
    refusal(&file, |_| {}, "bake-scheme-twice");
}

// Exercise the lowerer's defenses against incomplete checked generations.
#[test]
fn missing_page_type() {
    refusal(
        &contract_syntax::parse(&format!(
            "{}  view:\n    text \"ok\"\n",
            FEED.split("  derive rows").next().unwrap()
        ))
        .unwrap(),
        |c| {
            c.types.components[0].resources[0] = contract_types::Ty::String;
        },
        "lower-pages-type",
    );
}

#[test]
fn missing_signature() {
    let s = "component App:\n  view:\n    canvas surface=paint(2)\n";
    refusal(
        &contract_syntax::parse(s).unwrap(),
        |c| {
            c.types.components[0] = contract_types::ComponentTypes::default();
        },
        "lower-surface-signature",
    );
}

// Exercise the exact private module used by the crate. The baseline uses
// the unmodified copy next to the standalone driver.
#[cfg(test)]
#[path = "../src/root_names.rs"]
mod audit_names;
#[cfg(not(test))]
#[path = "root_names.rs"]
mod audit_names;

#[test]
fn first_and_slots() {
    let names = audit_names::first(["x", "x", "y"].into_iter());
    assert_eq!(names.len(), 2);
    assert_eq!((names["x"], names["y"]), (0, 2));
    let file = contract_syntax::parse(
        "component App:\n  state a = 0\n  mutation m as shape string\n  view:\n    text \"root\"\n",
    )
    .unwrap();
    let mut root = file.components[0].clone();
    let mut shadowed = root.mutations[0].clone();
    shadowed.name = "a".into();
    root.mutations.push(shadowed);
    let slots = audit_names::slots(&root);
    assert_eq!(slots.len(), 2);
    assert_eq!(slots["a"], Ok(0));
    assert_eq!(slots["m"], Err(0));
}

#[test]
fn compiled_effect() {
    let mut file = module_file();
    let values = vec!["1e20"; 500].join(",");
    file.modules[0].substitute = format!(r#"{{"effect":true,"x":[{values}]}}"#);
    let mut checked =
        contract_types::check_all(&file, true, contract_lower::tags::style, None).unwrap();
    let analysis = contract_analyze::check(&checked).unwrap();
    checked.types.components[0]
        .sources
        .insert("ping".into(), (vec![], contract_types::Ty::Unit));
    let (p, _) = contract_lower::lower_all(
        &checked,
        &analysis,
        None,
        CaptureSites::Publication { omissions: false },
        Profile::Web,
        None,
    )
    .unwrap();
    let expanded = vec!["1e+20"; 500].join(",");
    assert_eq!(
        p.str(p.modules[0].substitute),
        format!(r#"{{"compiledEffect":true,"effect":true,"x":[{expanded}]}}"#)
    );
}

#[test]
fn bad_method() {
    let src = "source products() -> string:\n  url \"https://products.example/items\"\n  method \"get\"\ncomponent App:\n  view:\n    text \"ok\"\n";
    refusal(&contract_syntax::parse(src).unwrap(), |_| {}, "source-line");
}

#[test]
fn state_dependent_keep() {
    let src = r#"source note(id: string) -> string:
  url "https://notes.example/notes/{id}"
component App:
  state draft = ""
  resource list = note(draft) else empty() keep
  view:
    text "Notes"
"#;
    refusal(
        &contract_syntax::parse(src).unwrap(),
        |_| {},
        "lower-resource-keep-identity",
    );
}

#[test]
fn module_options() {
    let mut file = contract_syntax::parse(
        "type Ping__options = {\n  title: string,\n}\ncomponent App:\n  view:\n    text \"ok\"\n",
    )
    .unwrap();
    let mut module = module_file().modules.remove(0);
    module.name = "Ping".into();
    module.declared = "Ping".into();
    file.modules.push(module);
    let (plan, _) = lower_file(&file);
    assert_eq!(
        plan.sources[plan.modules[0].source.0 as usize].params.len,
        1
    );
}

#[test]
fn empty_and_absent_schemes() {
    let mut file = module_file();
    file.modules[0].substitute = r#"{"images":{"scheme":""}}"#.into();
    let mut other = file.modules[0].clone();
    other.name = "pong".into();
    other.declared = "pong".into();
    other.package = "other".into();
    other.substitute = r#"{"images":{"scheme":"\u+000"}}"#.into();
    file.modules.push(other);
    let (plan, _) = lower_file(&file);
    assert_eq!(plan.modules.len(), 2);
}
