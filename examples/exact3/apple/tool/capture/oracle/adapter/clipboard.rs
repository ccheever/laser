use super::*;
use crate::capture_bridge as k;
pub use crate::capture_bridge::clipboard_writer;

pub(crate) fn select(
    plan: &exact_plan::Plan,
    manifest: &serde_json::Value,
    standalone: bool,
) -> std::result::Result<bool, String> {
    let selected = clipboard_writer(plan, manifest)?;
    match k::at_clipboard_select(selected, standalone).unwrap() {
        0 => Ok(false),
        1 => Ok(true),
        2 => Err(k::render(15, 0, 0, "")),
        _ => unreachable!(),
    }
}
pub(super) fn link(prefix: &str, h: &mut String, s: &mut String, sources: &mut Vec<PathBuf>) {
    register(prefix, h, s);
    k::paths(sources, k::render(14, 0, 2, prefix))
}
pub fn register(prefix: &str, h: &mut String, s: &mut String) {
    k::pair(14, 0, prefix, h, s)
}

pub fn attach(
    out: &Path,
    sdk: &str,
    triple: &str,
    cache: &Path,
    args: &mut Vec<String>,
    mut link: Option<&mut Vec<String>>,
) -> Result<()> {
    let mut module = out.to_owned();
    let mut flags = Vec::new();
    let mut content = String::new();
    let reuse = link.is_some();
    let mut step = 0;
    loop {
        step = k::at_clipboard_attach(step, reuse, true).unwrap();
        if step == 0 {
            return Ok(());
        }
        let request = k::render(16, step, reuse as u32, "");
        let effect = (|| -> Result<()> {
            match step {
                1 => {
                    let mut parts = request.lines();
                    content = exact_module_schema::codegen::generate_swift6(
                        &exact_pkg_clipboard::schema(),
                        parts.next().unwrap(),
                        parts.next().unwrap(),
                    )?
                    .content;
                }
                2 => {
                    let file = out.join(&request);
                    fs::write(&file, &content).map_err(|e| format!("{}: {e}", file.display()))?;
                }
                3 => flags = native_views::reuse::cache_flags(cache)?,
                5 => module = native_views::reuse::sdk_directory(out, &request, args)?,
                4 | 6 | 7 | 8 => {
                    let mut command = Vec::new();
                    let mut dst = if step <= 6 { &mut command } else { &mut *args };
                    for arg in request.lines() {
                        match arg {
                            "$link" => dst = link.as_deref_mut().unwrap(),
                            "$flags" => dst.extend_from_slice(&flags),
                            "$sdk" => dst.push(sdk.to_owned()),
                            "$triple" => dst.push(triple.to_owned()),
                            "$build" => dst.push(out.display().to_string()),
                            _ => {
                                let path = if let Some(name) = arg.strip_prefix("$root/") {
                                    root().join(name)
                                } else if let Some(name) = arg.strip_prefix("$build/") {
                                    out.join(name)
                                } else if let Some(name) = arg.strip_prefix("$module/") {
                                    module.join(name)
                                } else {
                                    assert!(!arg.starts_with('$'));
                                    dst.push(arg.into());
                                    continue;
                                };
                                dst.push(path.display().to_string());
                            }
                        }
                    }
                    if step <= 6 {
                        run_swift(&command, cache)?;
                    }
                }
                _ => unreachable!(),
            }
            Ok(())
        })();
        if let Err(e) = effect {
            assert_eq!(k::at_clipboard_attach(step, reuse, false).unwrap(), 0);
            return Err(e);
        }
    }
}
