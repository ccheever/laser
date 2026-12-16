// Two public negative controls are not invoked by the original suites.
// Exercise these only in the extra probe build.
#[cfg(test)]
fn mode_probe(check: fn(&Plan, &Path) -> AppTermination) {
    let plan = crate::compile("component App\n  view\n    text \"ok\"\n").unwrap();
    let app = std::env::temp_dir().join(format!("mode-probe-{}",std::process::id()));
    std::fs::create_dir_all(&app).unwrap();
    let report = check(&plan, &app);
    assert_eq!(report.entries.len(), 1);
    assert_eq!(report.entries[0].source, "app.contract");
    std::fs::remove_dir_all(app).unwrap();
}

#[test]
fn analysis_probe_omitting_bindings() {
    mode_probe(check_app_termination_omitting_bindings)
}

#[test]
fn analysis_probe_without_entry_maps() {
    mode_probe(check_app_termination_without_entry_maps)
}
