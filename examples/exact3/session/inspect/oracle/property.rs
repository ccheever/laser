// The command needs only admission or the full refusal, not StyleId.
fn main() {
    for name in [
        "text_color",
        "row_gap",
        "opacity",
        "testId",
        "test-id",
        "TEST_ID",
        "text-color",
        "TextColor",
        "row_ga",
        "",
        "π",
        "padding",
        "gap",
        "color",
        "font_size",
        "bad",
    ] {
        let error = exact_style::style_property(name).err().unwrap_or_default();
        println!("{}", serde_json::json!([name, error]));
    }
}
