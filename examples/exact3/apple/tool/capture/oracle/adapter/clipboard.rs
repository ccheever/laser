use super::*;
use crate::capture_bridge as k;
pub use crate::capture_bridge::clipboard_writer;

pub(crate) fn select(
    plan: &exact_plan::Plan,
    manifest: &serde_json::Value,
    standalone: bool,
) -> std::result::Result<bool, String> {
    k::select_writer(plan, manifest, standalone)
}
pub(super) fn link(prefix: &str, h: &mut String, s: &mut String, sources: &mut Vec<PathBuf>) {
    register(prefix, h, s);
    k::paths(sources, k::render(14, 0, 2, ""))
}
pub fn register(prefix: &str, h: &mut String, s: &mut String) {
    h.push_str(&k::window(0, prefix, ""));
    s.push_str(&k::window(1, prefix, ""));
}

pub fn attach(
    out: &Path,
    sdk: &str,
    triple: &str,
    cache: &Path,
    args: &mut Vec<String>,
    mut link: Option<&mut Vec<String>>,
) -> Result<()> {
    use std::os::unix::ffi::OsStrExt;
    let base = root();
    let mut module = out.to_owned();
    let mut flags = Vec::new();
    let mut content = String::new();
    let reuse = link.is_some();
    let mut step = 0;
    loop {
        let mut text = [0u8; 768];
        let mut rows = [0u32; 99];
        let paths = [
            base.as_os_str().as_bytes(),
            out.as_os_str().as_bytes(),
            module.as_os_str().as_bytes(),
        ];
        let [root_end, build_end, module_end] =
            paths.map(|p| p.last_chunk::<1>().map_or(&[][..], |b| &b[..]));
        let used = k::at_capture_request(
            step, reuse, root_end, build_end, module_end, &mut text, &mut rows,
        )
        .unwrap();
        assert_eq!(used, 3 + 3 * rows[1]);
        step = rows[0];
        // Decode the K scatter/gather table. No part of a loan is parsed.
        let cache_args: Vec<&[u8]> = flags.iter().map(String::as_bytes).collect();
        let inputs: [&[&[u8]]; 7] = [
            &[b""],
            &[paths[0]],
            &[paths[1]],
            &[paths[2]],
            &[sdk.as_bytes()],
            &[triple.as_bytes()],
            &cache_args,
        ];
        let (first, second) = rows[3..used as usize].split_at(3 * rows[2] as usize);
        let bytes = |words: &[u32]| -> Vec<Vec<u8>> {
            words
                .chunks_exact(3)
                .flat_map(|r| {
                    let tail = &text[r[1] as usize..][..r[2] as usize];
                    inputs[r[0] as usize]
                        .iter()
                        .map(move |&prefix| [prefix, tail].concat())
                })
                .collect()
        };
        let (first, second) = (bytes(first), bytes(second));
        let strings = |raw: Vec<Vec<u8>>| -> Vec<String> {
            raw.into_iter()
                .map(|b| String::from_utf8_lossy(&b).into_owned())
                .collect()
        };
        if step == 0 {
            return Ok(());
        }
        let effect = (|| -> Result<()> {
            match step {
                1 => {
                    let words = strings(first);
                    content = k::swift::content(&words[0], &words[1])?;
                }
                2 => {
                    let raw = first;
                    let file = Path::new(std::ffi::OsStr::from_bytes(&raw[0]));
                    fs::write(file, &content).map_err(|e| {
                        let name = file.to_string_lossy();
                        let message = e.to_string();
                        k::window(2, &name, &message)
                    })?;
                }
                3 => flags = native_views::reuse::cache_flags(cache)?,
                4 | 6 => {
                    run_swift(&strings(first), cache)?;
                }
                5 => module = native_views::reuse::sdk_directory(out, &strings(first)[0], args)?,
                7 | 8 => {
                    args.extend(strings(first));
                    if !second.is_empty() {
                        link.as_deref_mut().unwrap().extend(strings(second));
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
