#[test]
fn ah_generated() {
    if std::env::var("AH_MODE").unwrap() != "capture" {
        crate::flight::compare();
    }
}
