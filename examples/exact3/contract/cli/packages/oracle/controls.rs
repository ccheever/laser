use super::*;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::sync::Arc;
#[path = "probe_files.rs"]
mod captures;
#[path = "probe_providers.rs"]
mod exports;
#[path = "probe_json.rs"]
mod predicates;
#[path = "probe_reader.rs"]
mod queries;
include!("probe_placed.rs");

thread_local! {
    static BINDINGS: RefCell<Vec<String>> = const {RefCell::new(Vec::new())};
}
pub(crate) fn visited(name: &str) -> bool {
    BINDINGS.with_borrow_mut(|entries| entries.push(name.to_owned()));
    std::env::var("POISON").as_deref() == Ok(name)
}
fn compare<T: PartialEq + std::fmt::Debug + Clone>(
    entry: &str,
    reference: T,
    adapter: impl FnOnce() -> T,
) {
    BINDINGS.with_borrow_mut(Vec::clear);
    let restore = std::env::var("RESTORE").as_deref() == Ok(entry);
    let got = if restore {
        reference.clone()
    } else {
        adapter()
    };
    assert_eq!(got, reference, "adapter result {entry}");
    assert!(
        BINDINGS.with_borrow(|seen| seen.iter().any(|e| e == entry)),
        "missing runtime binding {entry}"
    );
    println!("{entry}");
}
fn capture() {
    let root = std::env::current_dir().unwrap().join("probe-input");
    fs::create_dir_all(&root).unwrap();
    let r = resolve::Resolved {
        key: root.join("exact.json"),
    };
    let mut store = None;
    let mut model = capture_generate::DeclarationFiles::default();
    compare("cli_capture_begin", (), || {
        store = Some(captures::DeclarationFiles::default())
    });
    let mut store = store.unwrap();
    for (i, entry) in ["cli_capture_read", "cli_capture_complete"]
        .into_iter()
        .enumerate()
    {
        let path = resolve::Resolved {
            key: root.join(format!("long{i}")),
        };
        fs::write(&path.key, "loan".repeat(90)).unwrap();
        compare(entry, model.read(&path, &root).unwrap(), || {
            store.read(&path, &root).unwrap()
        });
    }
    fs::write(&r.key, "retained").unwrap();
    let expected = model.read_at(&root, &r.key).unwrap();
    let mut first = None;
    compare("cli_capture_read_at", expected.clone(), || {
        let text = store.read_at(&root, &r.key).unwrap();
        first = Some(text.clone());
        text
    });
    fs::write(&r.key, "new").unwrap();
    let hit = model.read_at(&root, &r.key).unwrap();
    compare(
        "cli_capture_canonical",
        (hit.clone(), Arc::ptr_eq(&expected, &hit)),
        || {
            let text = store.read_at(&root, &r.key).unwrap();
            let same = Arc::ptr_eq(&text, first.as_ref().unwrap());
            (text, same)
        },
    );
    let outside = root.join("absent");
    compare(
        "cli_capture_refusal",
        model.read_at(&outside, &r.key).unwrap_err().to_string(),
        || store.read_at(&outside, &r.key).unwrap_err().to_string(),
    );
}
pub fn run() {
    let j = json!("json<string>");
    compare("cli_is_json", json_reference::is_json(&j), || {
        predicates::is_json(&j)
    });
    compare(
        "cli_json_holds",
        json_reference::json_holds("string"),
        || predicates::json_holds("string"),
    );
    capture();
    compare(
        "cli_exported_owner",
        generate::selected_owner("pkg", Some("./p")),
        || exports::owner("pkg", Some("./p")),
    );
    compare(
        "cli_endorsed",
        generate::candidate("./p", "./one/exact.json"),
        || exports::target("./p", Some("./one/exact.json")),
    );
    let doc = r#"{"kind":"implementation"}"#;
    compare(
        "cli_provider_digest",
        Some(contract::plan_digest(doc.as_bytes())),
        || exports::digest(Some("implementation"), doc),
    );
    fs::create_dir_all(root::sdk_root().join("packages/pkg")).unwrap();
    let pkg = r#"{"dependencies":{"a":1}}"#;
    let names = serde_json::from_str::<Vec<String>>(&answer(2, pkg, "").unwrap()).unwrap();
    compare("cli_package_query_2", names, || {
        queries::names(2, pkg.as_bytes(), "")
    });
    let view = r#"{"kind":"interface","views":{"book-card":{}}}"#;
    compare(
        "cli_package_query_3",
        answer(3, view, "book-card").unwrap().into_bytes(),
        || queries::query(3, view.as_bytes(), "book-card").unwrap(),
    );
    let span = Span::at(1, 0, 9, 1);
    let doc = json!({"name":"@exact/p","kind":"interface","shapes":{"S":{"a":"option<string>"}},"groups":{"g":["f"]},"options":{"k":"shape-name"}});
    compare(
        "cli_declaration_shapes",
        declaration::shape_input(&doc, span),
        || generated_shapes::shapes(&serde_json::to_vec(&doc).unwrap(), span),
    );
    let image = json!({"scheme":"a","grants":["one"]});
    compare(
        "cli_package_project_0",
        declaration::agent_words(&j),
        || generated_shapes::words(&j),
    );
    compare(
        "cli_package_project_1",
        declaration::images(&image).map(|_| ()),
        || generated_shapes::images(image.as_object().unwrap()),
    );
    compare(
        "cli_package_project_4",
        implementation::group_members(&doc, "g"),
        || generated_shapes::members(&doc, "g"),
    );
    let file = File {
        modules: vec![declaration::entry("f")],
        ..Default::default()
    };
    compare(
        "cli_package_project_5",
        implementation::groups(&doc, &file),
        || generated_shapes::groups(&doc, ["f"].into_iter()),
    );
    compare("cli_package_project_7", views::extension("@x/name"), || {
        generated_shapes::extension("@x/name")
    });
    compare(
        "cli_package_project_8",
        identity(&doc, None, Origin::Other).map(|_| ()),
        || generated_shapes::identity(&doc, None, false),
    );
    compare(
        "cli_package_project_9",
        answer(9, r#"["book-card",null,"p"]"#, ""),
        || generated_shapes::merge("book-card", None, "p"),
    );
    let m = doc["options"].as_object().unwrap();
    compare(
        "cli_package_project_10",
        declaration::ref_fields(m, span),
        || generated_shapes::fields(m, span),
    );
    let ty = " option<enum<a | b>[]> ";
    compare(
        "cli_package_project_11",
        declaration::ref_ty(ty, span),
        || generated_shapes::type_expr(ty, span),
    );
    compare(
        "cli_package_project_12",
        declaration::ref_names(&doc, &doc),
        || generated_shapes::shape_names(&doc, &doc),
    );
    let bytes = json!("bytes");
    compare(
        "cli_package_project_13",
        declaration::ref_bytes(&bytes, &doc),
        || generated_shapes::carries(&bytes, &doc),
    );
    compare("cli_package_project_14", declaration::ref_bare(ty), || {
        generated_shapes::bare(ty)
    });
    let graph = [
        json!({"name":"a","grantedBy":"b"}),
        json!({"name":"b","grantedBy":"a"}),
    ];
    compare(
        "cli_package_project_15",
        permission_reference::acyclic(&graph),
        || generated_shapes::acyclic(&graph),
    );
    let sample =
        json!({"name":"local/p","schemaVersion":1,"operations":[{"name":"f","slice":"hi"}]});
    compare(
        "cli_package_project_17",
        answer(6, &sample.to_string(), "dg"),
        || typed_generate::schema(&sample, "dg"),
    );
    compare(
        "cli_package_project_18",
        generate::request("hi", "dg"),
        || generated_shapes::request("hi", "dg"),
    );
    include!("probe_plan.rs");
}
