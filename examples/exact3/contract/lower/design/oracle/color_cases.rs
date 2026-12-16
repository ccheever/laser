#[test]
fn design_raw_colors() {
    for on in [false,true] {
        let active=on.then_some(("--brand","brand.icc","perceptual"));
        let _scope=exact_kernel_style::style::profiled::declarations(active);
        for text in ["color(--brand 1 0 0)","color(--brand 1 0 0 / 0.5)","color(--other 0 0 1)",
                     "color(--brand)","color(--brand 1 0 nope)","color(--brand 0 1 2 3)",
                     "#123456","transparent","not_a_color","Canvas","-exact-label"] {
            println!("DESIGN {}",serde_json::json!(["paint",on,text,parses(text)]));
        }
    }
}
