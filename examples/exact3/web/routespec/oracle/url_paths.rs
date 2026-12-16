#[test]
fn routespec_url_paths() {
    use routespec_ffi::exercise;
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path();
    let file = app.join("app.contract");
    std::fs::write(&file, "routes nav\n  home \"/\"\ncomponent App\n  view\n    link href=top(nav).fragment\n      text \"Here\"\n").unwrap();
    let (raw, map) = contract::compile_path_mapped(&file).unwrap();
    let plan = Plan::new(&raw);
    let body = plan
        .bindings
        .iter()
        .find(|b| reads(&plan, b.expr, false).is_some())
        .unwrap()
        .expr;
    let expected = reads(&plan, body, false);
    assert_eq!(
        exercise("reads", "web_url_inputs_read", || super::reads(
            &plan, body, false
        )),
        expected
    );
    assert_eq!(
        exercise("reads_in", "web_url_inputs_read", || super::reads_in(
            &plan, body, None, false
        )),
        expected
    );
    assert_eq!(
        exercise("needed", "web_url_inputs_read", || super::needed(&plan)),
        needed(&plan)
    );
    assert_eq!(
        exercise("shared_hrefs", "web_routespec_hrefs", || {
            super::shared_hrefs(&plan)
        }),
        shared_hrefs(&plan)
    );
    for name in ["web_routespec_admit", "web_routespec_diagnose"] {
        assert_eq!(
            exercise("admit", name, || super::admit(&plan, &map, app, false)),
            admit(&plan, &map, app, false)
        );
    }
}
