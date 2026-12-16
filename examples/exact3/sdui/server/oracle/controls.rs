// Compile a separate return-Rust variant for every public projection
// that has access to both implementations. Test each in its own process.
use super::{example, expr, ffi, layout, reference, sdk, tex};
use std::collections::BTreeMap;

fn compare<T: PartialEq + std::fmt::Debug, const BYPASS: bool>(
    entry: &str,
    native: &str,
    call: impl Fn() -> T,
    original: impl Fn() -> T,
    alternate: T,
) {
    let expected = original();
    assert_ne!(
        expected, alternate,
        "indistinguishable witnesses for {entry}"
    );
    assert_eq!(call(), expected, "normal {entry}");
    let before = ffi::last_call().1;
    ffi::set_challenge(true);
    let got = call();
    ffi::set_challenge(false);
    let last = if entry == "layout_diagram" {
        ("ss_diagram_message", before + 2)
    } else {
        (native, before + 1)
    };
    assert_eq!(ffi::last_call(), last, "missing native result for {entry}");
    // A bypass may call the real K entry before discarding its output.
    let answer = if BYPASS { original() } else { got };
    if answer != alternate {
        eprintln!("discarded native result for {entry}");
        std::process::exit(41)
    }
}

pub fn check<const BYPASS: bool>(entry: &str) {
    let ctx = reference::ParseCtx {
        cells: &BTreeMap::new(),
        calcs: &BTreeMap::new(),
        tables: &[],
        loop_var: None,
    };
    let spec = reference::DiagramSpec {
        kind: reference::DiagramKind::Flowchart,
        nodes: vec![reference::DiagramNode {
            id: "n".into(),
            label: "n".into(),
        }],
        edges: vec![],
    };
    let large = reference::DiagramSpec {
        nodes: vec![spec.nodes[0].clone(); 65],
        ..spec.clone()
    };
    let rules = exact_sdui_wire::math_layout::MathLayout {
        width: 1.,
        height: 1.,
        baseline: 0.,
        rules: vec![],
        runs: vec![],
    };
    let headers = BTreeMap::from([("host".to_string(), "test".to_string())]);
    macro_rules! case {
        ($native:literal,$call:expr,$original:expr,$alt:expr) => {
            compare::<_, BYPASS>(entry, $native, || $call, || $original, $alt)
        };
    }
    match entry {
        "validate_first_party_url" => case!(
            "ss_validate_first_party_url",
            sdk::validate_first_party_url("https://user@h/", false),
            reference::validate_first_party_url("https://user@h/", false),
            reference::validate_first_party_url("https://userXh/", false)
        ),
        "parse_formula" => case!(
            "ss_parse_formula",
            expr::parse_formula("1", &ctx),
            reference::parse_formula("1", &ctx),
            reference::parse_formula("2", &ctx)
        ),
        "parse_interp" => case!(
            "ss_parse_formula",
            expr::parse_interp("1", &ctx),
            reference::expr_parser::parse_interp("1", &ctx),
            reference::expr_parser::parse_interp("2", &ctx)
        ),
        "parse_query" => case!(
            "ss_parse_query",
            example::k::query("/?a=1"),
            example::query("/?a=1"),
            example::query("/?a=2")
        ),
        "request_host_name" => case!(
            "ss_request_host_name",
            example::k::host(&headers),
            example::host(&headers),
            example::host(&BTreeMap::new())
        ),
        "parse_tex_to_math_ast" => case!(
            "ss_parse_tex_to_math_ast",
            tex::parse_tex_to_math_ast("1"),
            reference::parse_tex_to_math_ast("1"),
            reference::parse_tex_to_math_ast("2")
        ),
        "compile_tex_to_wire" => case!(
            "ss_compile_tex_to_wire",
            tex::compile_tex_to_wire("1"),
            reference::compile_tex_to_wire("1"),
            reference::compile_tex_to_wire("2")
        ),
        "lower_math_rules_to_vector" => case!(
            "ss_lower_math_rules_to_vector",
            tex::lower_math_rules_to_vector(&rules),
            reference::lower_math_rules_to_vector(&rules),
            reference::lower_math_rules_to_vector(&exact_sdui_wire::math_layout::MathLayout {
                width: 2.,
                ..rules.clone()
            })
        ),
        "layout_diagram" => case!(
            "ss_layout_diagram",
            layout::layout_diagram(&spec),
            reference::layout_diagram(&spec),
            reference::layout_diagram(&large)
        ),
        _ => panic!("no differential control for {entry}"),
    }
}
