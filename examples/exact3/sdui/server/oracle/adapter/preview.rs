pub fn dry_run_widget(jsonl: &str) -> DryRunReport {
    let mut compiler = JsonlCompiler::new();
    let mut diagnostics = vec![];
    for line in jsonl.lines() {
        if let Err(e) = compiler.feed_line_checked(line) {
            diagnostics.push(e)
        }
    }
    compiler.preview(diagnostics)
}
