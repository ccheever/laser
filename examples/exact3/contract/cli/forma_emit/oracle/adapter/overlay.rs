// Scratch library bridge to the private producer. No Rust CompileSession
// or with_cx callback runs on the CSS overlay route.
/// Fresh cache backing a single CSS admission attempt.
#[derive(Default)]
pub struct FeCache(cache::SessionCache);

/// Compile an app with the design selected by the pending K request.
pub fn fe_overlay(
    lease: &mut FeCache,
    app: &std::path::Path,
    design: &std::path::Path,
    text: &str,
) -> Vec<(Option<std::path::PathBuf>, u32, u32, String, String)> {
    let mut cx = cx::CompileCx {
        design_overlay: Some((cx::design_key(design), text.into())),
        cache: Some(&mut lease.0),
        ..Default::default()
    };
    compile_path_all_in(&mut cx, app, false)
        .err()
        .unwrap_or_default()
        .into_iter()
        .map(|e| (e.file.map(std::path::PathBuf::from), e.span.line, e.span.col, e.id, e.message))
        .collect()
}
