use laser_core::SourceMap;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
pub(crate) struct Inputs {
    pub sources: SourceMap,
    pub in_memory: bool,
    pub paths: Vec<PathBuf>,
    pub canonical_paths: Vec<PathBuf>,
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
            .flat_map(|(p, (_, t))| [p.as_os_str().as_encoded_bytes(), t.as_bytes()])
            .collect::<Vec<_>>();
        let revision = laser_core::revision_of(&parts);
        let mut sources = SourceMap::new();
        let mut paths = Vec::new();
        let mut canonical_paths = Vec::new();
        for (canonical, (path, text)) in files {
            sources.add(path.to_string_lossy(), text);
            paths.push(path);
            canonical_paths.push(canonical);
        }
        Ok(Self {
            sources,
            in_memory: false,
            paths,
            canonical_paths,
            revision,
        })
    }
}
fn collect(
    path: &Path,
    files: &mut BTreeMap<PathBuf, (PathBuf, String)>,
    errors: &mut Vec<String>,
) {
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
            Ok(text) => match path.canonicalize() {
                Ok(canonical) => {
                    if let Some((previous, _)) = files.get(&canonical) {
                        errors.push(format!(
                            "{}: same source file given twice (also {})",
                            path.display(),
                            previous.display()
                        ));
                    } else {
                        files.insert(canonical, (path.to_path_buf(), text));
                    }
                }
                Err(e) => errors.push(format!("{}: {e}", path.display())),
            },
            Err(e) => errors.push(format!("{}: {e}", path.display())),
        }
    }
}

// Components preserve a literal backslash on Unix; text replacement does not.
pub(crate) fn normalize(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::CurDir => (),
            std::path::Component::ParentDir
                if normalized.file_name().is_some_and(|p| p != "..") =>
            {
                normalized.pop();
            }
            _ => normalized.push(component.as_os_str()),
        }
    }
    normalized
}

// @ref LLP 0001.002#3-modules-packages-and-visibility — npm manifests alone do not define Laser packages.
pub(crate) fn laser_package(path: &Path) -> bool {
    fs::read_to_string(path.join("package.json"))
        .ok()
        .and_then(|text| laser_core::Json::parse(&text).ok())
        .is_some_and(|manifest| manifest.get("laser").is_some())
}
