
// Supplemental diagnostic only. The Cargo integration suite runs the
// original file unchanged before this copy gains the isolated pair.
#[test]
fn bindings_matrix_pair() {
    let rows = mechanisms();
    let id = |name| rows.iter().position(|r| r.name == name).unwrap();
    let a = id("owned-delayed-state");
    let b = id("design-mode");
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path().join("app");
    let site = dir.path().join("site");
    let mut passed = 0;
    for step in 0..10 {
        // Reuse the app directory as the original matrix does. The
        // second half alternates design-token and design-mode inputs.
        if step >= 5 {
            if site.exists() {
                fs::remove_dir_all(&site).unwrap();
            }
            let _ = publish(&rows, &[a, b - 1], &app, &site);
        }
        if site.exists() {
            fs::remove_dir_all(&site).unwrap();
        }
        let result = publish(&rows, &[a, b], &app, &site);
        if qualifies("owned-delayed-state+design-mode", result.exit_code, &result.findings) {
            passed += 1;
        } else {
            eprintln!("step {step} returned {:?}", result.findings);
        }
    }
    println!("PAIR {passed}/10");
    assert_eq!(passed, 10);
}
