#[test]
fn admission_route_probe() {
    let directory=tempfile::tempdir().unwrap();
    let app=directory.path();
    std::fs::write(app.join("app.json"),r#"{"app":{"id":"org.exact.test","name":"Test"}}"#).unwrap();
    let p=contract::compile("component App:\n  view:\n    input type=\"file\" aria-label=\"Photo\"\n").unwrap();
    let r=admit_ios_plan(&p,app,false);
    assert_eq!(r,reference::admit_ios_plan(&p,app,false));
    assert_eq!(check_ios_plan(&p,app,false,false),reference::check_ios_plan(&p,app,false,false));
    let rows=r.unwrap_err();
    assert_eq!(rows[0].sites(),reference::sites(&rows[0]));
    assert_eq!(format_refusal_guidance("prop.navigationGrabber"),reference::format_refusal_guidance("prop.navigationGrabber"));
    assert_eq!(product_refusals(&p,true,false),reference::product_refusals(&p,true,false));
    assert_eq!(bar_menu_nodes(&p),reference::bar_menu_nodes(&p));
    assert_eq!(ios_links(&p,false,false,false,false),reference::ios_links(&p,false,false,false,false));
    println!("answers match");
}
