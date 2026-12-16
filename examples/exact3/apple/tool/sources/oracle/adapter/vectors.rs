use super::*;
use crate::at_sources as k;

#[cfg(any(unix, test))]
pub(super) fn archive_recipes(simulator: bool) -> Vec<Vec<String>> {
    let text = k::bytes(|dst| k::at_sources_recipes(simulator, dst));
    text.split_terminator("\0\0")
        .map(|row| row.split('\0').map(String::from).collect())
        .collect()
}

pub(super) fn swift(
    out: &Path,
    sdk: &str,
    triple: &str,
    development: bool,
    cache: &Path,
    mut host: Option<&mut Vec<String>>,
) -> Result<PathBuf> {
    let mut job = [0; 3];
    let mut action = 0;
    let mut error = None;
    let mut flags = String::new();
    let mut module = PathBuf::new();
    let mut archive = PathBuf::new();
    loop {
        let sequence = job[2];
        action = k::at_sources_vector_step(
            &mut job,
            1,
            sequence,
            action,
            host.is_some(),
            error.is_none(),
        )
        .unwrap();
        error = match action {
            1 => native_views::reuse::sdk_directory(
                out,
                &k::bytes(k::at_sources_sdk_name),
                host.as_deref_mut().unwrap(),
            )
            .map(|path| module = path)
            .err(),
            2 => native_views::reuse::cache_flags(cache)
                .map(|words| {
                    for word in words {
                        flags.push_str(&word);
                        flags.push('\0');
                    }
                })
                .err(),
            3 => {
                let text = k::bytes(|dst| {
                    k::at_vectors_emit(
                        root().to_string_lossy().as_bytes(),
                        out.to_string_lossy().as_bytes(),
                        sdk.as_bytes(),
                        triple.as_bytes(),
                        module.to_string_lossy().as_bytes(),
                        flags.as_bytes(),
                        development,
                        host.is_some(),
                        dst,
                    )
                });
                let args: Vec<String> = text.split_terminator('\0').map(String::from).collect();
                archive = k::path(out, k::at_sources_archive);
                run_swift(&args, cache).err()
            }
            4 => return Ok(archive),
            5 => return Err(error.unwrap()),
            _ => unreachable!("vector request identity"),
        };
    }
}
