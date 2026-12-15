// Added only to a scratch copy of the library for a separate differential.
// No changes to the original unit or integration tests.
#[test]
fn web_split_publish_sites() {
    for (i, app) in [
        "apps/notes",
        "apps/web-fixture/routes",
        "web/tests/route-loading/read-routes",
        "web/tests/route-loading/stack-routes",
        "apps/shop",
    ].iter().enumerate() {
        let dest = std::path::PathBuf::from(std::env::var_os("SPLIT_SITES").unwrap());
        let result = crate::build_unmeasured(&crate::Build {
            app: std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(app),
            out: dest.join(i.to_string()),
            development: false,
            fragment: None,
        });
        assert_eq!(result.exit_code, 0, "{app}: {:?}", result.findings);
    }
}
