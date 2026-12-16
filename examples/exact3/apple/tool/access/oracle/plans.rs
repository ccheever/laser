// Called from the recording module, in the disposable copy of admit.rs.
fn fixture(label: &str, path: &Path) {
    let plan = contract::compile_path(path).unwrap_or_else(|e| panic!("{label}: {e:?}"));
    if label=="broken-manifest" { std::fs::write(path.with_file_name("app.json"), "{").unwrap(); }
    let v = views::project(&plan);
    fn hex(data: &[u8]) -> String { data.iter().map(|x|format!("{x:02x}")).collect() }
    println!("FIXTURE {}", serde_json::json!([
        label, hex(&v.bindings), hex(&plan.code), hex(&v.spans), hex(&v.text),
        crate::selection::alerts(&plan), crate::selection::test_identifiers(&plan)
    ]));
    let _ = check_ios_plan(&plan, path.parent().unwrap(), false, true);
}

#[test]
fn access_inputs() {
    crate::simulator::access_tree_inputs();
    let root = crate::root();
    let inputs = Path::new("tests");
    let dir = Path::new("target/access-inputs");
    std::fs::create_dir_all(dir).unwrap();
    for app in ["product-tabs","hello","apple-images","apple-alerts"] {
        fixture(app, &root.join("apps").join(app).join("app.contract"));
    }
    for name in ["alerts/alert_action_duplicates", "test_identifiers/app", "test_identifiers/alert",
                 "accessibility/hidden-row", "accessibility/hidden-region", "accessibility/hidden-prompt",
                 "accessibility/self-hidden-prompt"] {
        fixture(name,&inputs.join(format!("{name}.contract")));
    }
    std::fs::copy(root.join("apps/hello/app.json"),dir.join("app.json")).unwrap();
    let path = dir.join("app.contract");
    std::fs::copy(inputs.join("images/accessibility.contract"), &path).unwrap();
    fixture("image-accessibility", &path);
    for (name, suffix) in [("routed","screen"), ("plain","plain"), ("painted","painted"),
                           ("barred","painted"), ("containers","containers")] {
        let mut body=std::fs::read_to_string(inputs.join(format!("accessibility/duplicate-{suffix}.contract"))).unwrap();
        if name=="barred" { body=body.replace(" navigationBar=\"none\"", ""); }
        if name!="containers" { body=format!("fn stripCount() -> number = 3\n{body}"); }
        std::fs::write(&path,body).unwrap();
        fixture(name,&path);
    }
    status_products(dir).unwrap();
    // Exercise rejection on a borrowed fixture without modifying its original manifest.
    fixture("broken-manifest", &path);
}
