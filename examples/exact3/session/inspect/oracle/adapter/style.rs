mod trace;
fn text(trace: &StyleTrace, app: &Path) -> Result<String, String> {
    trace::render(trace, app, parts::PAGE)
}
