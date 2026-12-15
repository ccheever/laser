use super::link;
use exact_core_plan::{self as cp, StyleColumn};
use exact_plan::Plan;
use std::path::Path;

fn product(p: &Plan, source: &str, images: bool) {
    use cp::AdmissionHost;
    let host = AdmissionHost::CURRENT;
    let cb = matches!(
        host,
        AdmissionHost::UIKit | AdmissionHost::AppKit | AdmissionHost::AndroidCanvas
    ) && cp::clipboard_writer_required(p);
    let d = link::DYNAMIC
        .in_column(exact_kernel_style::style::metrics::column())
        .with_clipboard_writer(cb);
    let a = d.admit_on(host, p, |_, _| {}).unwrap();
    let facts = super::product::masks(
        p,
        &a.used,
        host,
        images,
        cb,
        link::plan_uses_host_commands(p),
        link::plan_uses_element_scroll(p),
    );
    let data = super::product::data(p, &a.used, false);
    let field = |key: &str| {
        source
            .lines()
            .rev()
            .find_map(|l| l.strip_prefix(key))
            .unwrap()
            .strip_suffix(',')
            .unwrap()
    };
    let mask = field("    property_mask: ").parse::<u32>().unwrap();
    let answer = field("    data: ");
    println!(
        "{}",
        serde_json::json!(["product", facts, data, mask, answer])
    );
}

fn driver(p: &Plan) {
    match link::emit_images(p) {
        Ok(s) => product(p, &s, true),
        Err(reason) => assert!(!reason.is_empty()),
    }
    let (flex, grid) =
        cp::solvers::<{ cp::GUARD_CALLS | cp::DISPLAY_TOGGLE | cp::OPTIONAL_DISPLAY }>(p);
    let buttons = p.nodes.iter().any(|n| cp::button_box(p, &n));
    let cols = cp::flex_columns(p);
    let layout = cp::needs_layout(p);
    let args = [layout, flex, grid, cols, buttons, false];
    println!(
        "{}",
        serde_json::json!(["layout", args, link::layout_link(p)])
    );
    if let Ok(src) = link::emit_tier2(p) {
        let mut args = args;
        args[5] = true;
        let selected = src
            .lines()
            .find_map(|l| l.strip_prefix("    layout: "))
            .unwrap()
            .strip_suffix(',')
            .unwrap();
        println!("{}", serde_json::json!(["layout", args, selected]));
    }
}
pub fn cases(root: &Path) {
    collections(root);
    let source = std::fs::read_to_string(root.join("engine/core-link/src/development.rs")).unwrap();
    for (name, account) in [("const DATA:", false), ("static ACCOUNT_SOURCES:", true)] {
        let expr = source
            .split_once(name)
            .unwrap()
            .1
            .split_once('=')
            .unwrap()
            .1
            .split_once(';')
            .unwrap()
            .0;
        let expr = expr.split_whitespace().collect::<String>();
        println!("{}", serde_json::json!(["dev_catalogue", account, expr]));
    }
    for name in ["requests", "src3-items"] {
        let file = root.join(format!("apps/web-fixture/{name}/app.contract"));
        let p = contract::compile(&std::fs::read_to_string(file).unwrap()).unwrap();
        product(&p, &link::emit(&p).unwrap(), cp::IMAGE_NODES);
    }
    let resources =
        std::fs::read_to_string(root.join("engine/core-link/tests/selected/resources.rs")).unwrap();
    let text = resources
        .split_once("r#\"")
        .unwrap()
        .1
        .split_once("\"#")
        .unwrap()
        .0;
    let page = contract::compile(text).unwrap();
    product(&page, &link::emit(&page).unwrap(), cp::IMAGE_NODES);
    let fixtures = root.join("engine/core-link/tests/fixtures");
    let mut p = contract::compile(
        &std::fs::read_to_string(fixtures.join("products/panel.contract")).unwrap(),
    )
    .unwrap();
    for n in [3, 2, 1, 0] {
        for (i, r) in p.routes.iter_mut().enumerate() {
            r.tab = i < n;
        }
        for accounts in [false, true] {
            let base = link::dynamic(StyleColumn::Web);
            let d = link::development(&p, StyleColumn::Web, accounts);
            let separate = !std::ptr::eq(base.data.unwrap(), d.data.unwrap());
            let tabs = p.routes.iter().map(|r| u8::from(r.tab)).collect::<Vec<_>>();
            println!(
                "{}",
                serde_json::json!([
                    "dev",
                    base.property_mask,
                    tabs,
                    accounts,
                    d.property_mask,
                    separate,
                    d.theme.is_some()
                ])
            );
        }
    }
    let mut files = std::fs::read_dir(fixtures.join("products"))
        .unwrap()
        .map(|f| f.unwrap().path())
        .collect::<Vec<_>>();
    files.sort();
    for file in files {
        if file.extension().unwrap() != "contract" {
            continue;
        }
        let plan = contract::compile(&std::fs::read_to_string(file).unwrap()).unwrap();
        driver(&plan);
    }
    for display in [
        "view",
        "row",
        "column",
        "view display=\"grid\" grid-template-columns=\"120px 1fr\"",
    ] {
        for child in [
            "text \"Hello\"",
            "button \"Go\"",
            "column",
            "row",
            "view display=\"grid\" grid-template-columns=\"1fr\"",
        ] {
            let source = format!("component App:\n  view:\n    {display}:\n      {child}\n");
            let p = contract::compile(&source).unwrap();
            driver(&p);
        }
    }
    for a in [
        "view",
        "row",
        "column",
        "view display=\"grid\" grid-template-columns=\"1fr\"",
    ] {
        for b in [
            "view",
            "view display=\"grid\" grid-template-columns=\"1fr\"",
        ] {
            let source=format!("component App\n  view\n    {a}\n      {b}\n        button width=40 height=32 aria-label=\"Go\"\n");
            let p = contract::compile(&source).unwrap();
            driver(&p);
        }
    }
    let mut empty = contract::compile("component App\n  view\n    text \"Hello\"\n").unwrap();
    empty.nodes.to_mut().clear();
    empty.bindings.to_mut().clear();
    driver(&empty);
}

fn collections(root: &Path) {
    let run = |path: &Path| {
        let p = contract::compile_path_collection_mapped(path).unwrap().plan;
        println!(
            "{}",
            serde_json::json!([
                "collection",
                super::product::collection(&p),
                link::emit_collection(&p)
            ])
        );
    };
    for f in [
        "engine/core-link/tests/fixtures/served_two_key.contract",
        "session/tests/fixtures/served-products/app.contract",
        "engine/origin/tests/fixtures/mapped_served.contract",
        "engine/origin/tests/fixtures/paged_served.contract",
        "apple/tool/tests/origin/default-order/app.contract",
        "engine/origin/tests/fixtures/notebook_projected.contract",
        "apps/notebook/app.contract",
    ] {
        run(&root.join(f));
    }
    let text = std::fs::read_to_string(
        root.join("engine/core-link/tests/fixtures/served_two_key.contract"),
    )
    .unwrap();
    std::fs::create_dir_all("collection").unwrap();
    let file = Path::new("collection/served.contract");
    std::fs::write(file, text.replace("order (org, id)", "order served")).unwrap();
    run(file)
}
