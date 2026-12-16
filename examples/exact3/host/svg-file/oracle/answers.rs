// Compiled twice through this macro against the stock module and the
// installed library. Project the results before comparing distinct types.
macro_rules! observe {
    ($module:ident,$entry:expr) => {{
        use $module as api;
        match $entry {
            "sniff" => api::sniff(b"<svg/>").to_string(),
            "natural" => api::natural(b"<svg/>").is_some().to_string(),
            "read" => api::Natural::read(&[("width".into(), "9".into())])
                .width
                .unwrap()
                .to_string(),
            "size" => api::Natural::default().size().0.to_string(),
            "fmt" => api::Error {
                line: 7,
                message: "x".into(),
            }
            .to_string(),
            "parse" => api::parse("<svg/>").is_ok().to_string(),
            "islands" => api::Document {
                ops: vec![api::SvgOp::CreateView {
                    id: 1,
                    node_type: exact_kernel_style::NodeType::from_wire(33).unwrap(),
                }],
                root: 1,
                svg: 1,
                natural: api::Natural::default(),
                warnings: vec![],
                text: false,
                fonts: vec![],
            }
            .islands()
            .to_string(),
            "decode" => api::xml::decode("&amp;", 1).unwrap(),
            "root_tag" => api::xml::root_tag("<svg/>").unwrap().0,
            "tokenize" => api::xml::tokenize("<svg/>")
                .unwrap()
                .events
                .len()
                .to_string(),
            _ => panic!("unregistered entry"),
        }
    }};
}

fn main() {
    let entry = std::env::var("SVG_REPLY").unwrap();
    let expected = std::env::args().nth(1).unwrap();
    let stock = observe!(crate, entry.as_str());
    let adapted = observe!(exact_svg_file, entry.as_str());
    assert_ne!(expected, stock);
    let observed = if std::env::args().nth(2).as_deref() == Some("discard") {
        stock
    } else {
        adapted
    };
    println!("reply {entry} {observed}");
    if observed != expected {
        std::process::exit(1);
    }
}
