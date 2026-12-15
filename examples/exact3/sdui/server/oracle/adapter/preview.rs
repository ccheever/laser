pub fn dry_run_widget(jsonl: &str) -> DryRunReport {
    let mut compiler = JsonlCompiler::new();
    let mut diagnostics = vec![];
    let mut start = 0;
    loop {
        let r = ss_bindings::ffi::ss_line_span(jsonl.as_bytes(), start).unwrap();
        if r == 0 {
            break;
        }
        let line = &jsonl[start as usize..r as u32 as usize];
        start = (r >> 32) as u32;
        if let Err(e) = compiler.feed_line_checked(line) {
            diagnostics.push(e)
        }
    }
    compiler.preview(diagnostics)
}
