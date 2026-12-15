// Read the original application inputs. The two platform tests keep
// their own build, symbol, simulator and Swift assertions.
pub(crate) fn control_apps() -> [(&'static str, exact_plan::Plan); 3] {
    let dates = include_str!("../tests/date_picker.rs");
    let gestures = include_str!("../tests/gestures.rs");
    let date = dates.split_once("fs::write(&source, r#\"").unwrap().1.split_once("\"#").unwrap().0;
    assert!(dates.contains("apps/hello/app.contract"));
    assert!(gestures.contains("root().join(\"apps/apple-gestures\")"));
    assert!(gestures.contains("app_dir.join(\"app.contract\")"));
    let load = |app: &str| {
        let path = exact_apple_tool::root().join(format!("apps/{app}/app.contract"));
        contract::compile_path(&path).unwrap()
    };
    [("date-plain", load("hello")),
     ("date-control", contract::compile(date).unwrap()),
     ("apple-gestures", load("apple-gestures"))]
}
