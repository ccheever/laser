#[test]
fn compare_navigation() {
    use crate::plan::Plan;
    use exact_plan::NodesId;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../apps/web-fixture");
    let (mut yes, mut no) = (0, 0);
    for name in ["navigation-shell", "tabs", "feed", "products"] {
        let compiled = contract::compile_path(&root.join(name).join("app.contract")).unwrap();
        let original = Plan::new(&compiled);
        let linked = Plan::new(&compiled);
        for i in 0..linked.nodes.len() {
            let site = NodesId(i as u32);
            let value = super::shell(&linked, site);
            assert_eq!(
                value,
                crate::resource::navigation_shell(&original, site),
                "{name} {i}"
            );
            if value {
                yes += 1
            } else {
                no += 1
            }
        }
    }
    assert!(yes > 0 && no > 0);
}
