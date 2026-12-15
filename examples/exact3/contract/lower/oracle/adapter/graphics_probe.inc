
#[test]
fn lower_adapter_graphics_probe() {
    use crate::svg::{check_svg_content, in_svg, is_element, is_length_prop};
    use contract_syntax::Span;
    let input = std::fs::read_to_string(std::env::var_os("CL_GRAPHICS_INPUT").unwrap()).unwrap();
    assert_eq!(input.lines().count(), 440);
    for line in input.lines() {
        let mut fields = line.split('\t');
        let tag = fields.next().unwrap();
        for actual in [
            is_element(tag),
            in_svg(true, Some(tag)),
            in_svg(false, Some(tag)),
            is_length_prop(tag),
        ] {
            assert_eq!(actual, fields.next().unwrap().parse::<bool>().unwrap(), "{tag}");
        }
        assert!(fields.next().is_none());
    }
    let at = Span::point(57, 8);
    assert!(!in_svg(true, None));
    check_svg_content("svg", false, None, at).unwrap();
    check_svg_content("g", true, None, at).unwrap();
    check_svg_content("stop", true, Some("linearGradient"), at).unwrap();
    for (tag, inside, parent, message) in [
        ("div", true, Some("g"), "`g` does not hold `div`"),
        ("g", true, Some(""), "`` does not hold `g`"),
        ("path", false, None, "`path` is an SVG element: it goes inside an `svg` or a `g`"),
        ("div", true, None, "an `svg` or `g` holds SVG elements (svg, g, path, polyline, polygon, circle, ellipse, line, rect), not `div`"),
    ] {
        let error = check_svg_content(tag, inside, parent, at).unwrap_err();
        assert_eq!(error.id, "lower-svg-content");
        assert_eq!(error.span, at);
        assert_eq!(error.message, message);
    }
}
