use exact_svg_file::*;

#[test]
fn call_sniff() {
    assert!(sniff(b"<svg/>"));
}
#[test]
fn call_natural() {
    assert!(natural(b"<svg/>").is_some());
}
#[test]
fn call_read() {
    assert_eq!(Natural::read(&[("width".into(),"9".into())]).width,Some(9.0));
}
#[test]
fn call_size() {
    assert_eq!(Natural::default().size(),DEFAULT_SIZE);
}
#[test]
fn call_fmt() {
    assert_eq!(Error{line:7,message:"x".into()}.to_string(),"line 7: x");
}
#[test]
fn call_parse() {
    assert!(parse("<svg/>").is_ok());
    let doc = parse("<svg><style>rect.a_b{fill:red}</style><rect class='a_b'/><text font-family='Arial'>x</text></svg>").unwrap();
    assert!(doc.warnings.is_empty());
}
#[test]
fn call_islands() {
    let doc = Document {
        ops: vec![SvgOp::CreateView { id: 1, node_type: exact_kernel_style::NodeType::from_wire(33).unwrap() }],
        root: 1, svg: 1, natural: Natural::default(), warnings: vec![], text: false, fonts: vec![],
    };
    assert!(doc.islands());
}
#[test]
fn call_decode() {
    assert_eq!(xml::decode("&amp;",1).unwrap(),"&");
}
#[test]
fn call_tokenize() {
    assert_eq!(xml::tokenize("<svg/>").unwrap().events.len(),1);
}
#[test]
fn call_root_tag() {
    assert_eq!(xml::root_tag("<svg/>").unwrap().0,"svg");
}
