pub fn dry_run_widget(jsonl: &str) -> DryRunReport {
    JsonlCompiler::new().preview(jsonl)
}
