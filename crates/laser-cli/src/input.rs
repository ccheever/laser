use laser_core::SourceMap;
use std::{collections::BTreeMap, fs, path::Path};
pub(crate) struct Inputs {
    pub sources: SourceMap,
    pub revision: String,
}
impl Inputs {
    pub fn read(paths: &[String]) -> Result<Self, String> {
        let mut files = BTreeMap::new();
        let mut errors = Vec::new();
        for path in paths {
            let p = Path::new(path);
            if p.is_file() && p.extension().is_none_or(|s| s != "lsr") {
                errors.push(format!("{path}: expected a .lsr file"));
            } else {
                collect(p, &mut files, &mut errors);
            }
        }
        if !errors.is_empty() {
            return Err(errors.join("\n"));
        }
        if files.is_empty() {
            return Err("no .lsr source files found".into());
        }
        let parts = files
            .iter()
            .flat_map(|(p, t)| [p.as_bytes(), t.as_bytes()])
            .collect::<Vec<_>>();
        let revision = laser_core::revision_of(&parts);
        let mut sources = SourceMap::new();
        for (path, text) in files {
            sources.add(path, text);
        }
        Ok(Self { sources, revision })
    }
}
fn collect(path: &Path, files: &mut BTreeMap<String, String>, errors: &mut Vec<String>) {
    let metadata = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) => {
            errors.push(format!("{}: {e}", path.display()));
            return;
        }
    };
    // Package walks must terminate even if a source tree contains a symlink cycle.
    if metadata.file_type().is_symlink() {
        errors.push(format!(
            "{}: symbolic links are not supported in source packages",
            path.display()
        ));
    } else if metadata.is_dir() {
        match fs::read_dir(path) {
            Ok(entries) => {
                let mut entries = entries
                    .filter_map(|e| match e {
                        Ok(e) => Some(e.path()),
                        Err(e) => {
                            errors.push(format!("{}: {e}", path.display()));
                            None
                        }
                    })
                    .collect::<Vec<_>>();
                entries.sort();
                for entry in entries {
                    collect(&entry, files, errors);
                }
            }
            Err(e) => errors.push(format!("{}: {e}", path.display())),
        }
    } else if metadata.is_file() && path.extension().is_some_and(|s| s == "lsr") {
        match fs::read_to_string(path) {
            Ok(text) => {
                files.insert(path.to_string_lossy().replace('\\', "/"), text);
            }
            Err(e) => errors.push(format!("{}: {e}", path.display())),
        }
    }
}
