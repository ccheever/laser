use exact_apple_tool::admit::format_refusal_guidance;

fn main() {
    let tests = include_str!("../src/admit_tests.rs");
    let key = tests.split_once("fn ios_links_sheet_properties_only_on_dialogs()").unwrap()
        .1.split_once("Some(\"").unwrap().1.split_once('"').unwrap().0;
    for raw in [key, "", "unknown", "value.style.field_sizing", "style.backdrop_filter",
        "list.window-insets", "handlers.event.transformgeometry", "handlers.refresh-target",
        "value.prop.navigationDetent", "value.prop.navigationGrabber", "prop.navigationGrabber",
        "prop.refreshing-target", "prop.navigationGrabber λstyle.backdrop_filter?",
        "handlers.refresh-target\0value.style.field_sizing", "prop.navigationDeten"] {
        let (key, hint) = format_refusal_guidance(raw);
        println!("{}", serde_json::json!([raw,key,hint]));
    }
}
