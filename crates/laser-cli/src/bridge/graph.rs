//! Flat executable graphs. Ask the same tsc that checks the program to
//! resolve module names. Empty overlays stand in for uncompiled K modules
//! only during discovery. Strict checking sees the actual generated types.
use super::{Result, program::tsc};
use std::{collections::BTreeSet, fs, path::Path, process::Command};

fn string(path: &Path) -> Result<String> {
    let s = path.to_str().ok_or("expected UTF-8 module path")?;
    if s.chars().any(char::is_control) {
        return Err("control character in module path".into());
    }
    Ok(crate::jstr(s))
}

pub(super) fn module_name(stem: &str) -> bool {
    !stem.is_empty()
        && !stem.starts_with('-')
        && stem
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

pub(super) fn discover(script: &Path, out: &Path) -> Result<Vec<String>> {
    let dir = script.parent().ok_or("expected script directory")?;
    let entry = script_name(script)?;
    let overlay = out.canonicalize()?.join("overlay");
    fs::create_dir(&overlay)?;
    let mut candidates = BTreeSet::new();
    for item in fs::read_dir(dir)? {
        let Some(name) = item?
            .file_name()
            .to_str()
            .and_then(|f| f.strip_suffix(".lsrk"))
            .filter(|n| module_name(n))
            .map(str::to_owned)
        else {
            continue;
        };
        fs::write(overlay.join(format!("{name}.ts")), "")?;
        fs::write(overlay.join(format!("{name}.d.lsrk.ts")), "")?;
        candidates.insert(name);
    }
    let config = format!(
        r#"{{"compilerOptions":{{"rootDirs":[{},{}],"types":[],"noLib":true,"module":"esnext","moduleResolution":"bundler","allowArbitraryExtensions":true}},"files":[{}]}}"#,
        string(dir)?,
        string(&overlay)?,
        string(&script)?
    );
    fs::write(overlay.join("graph.json"), config)?;
    let listing = Command::new(tsc())
        .current_dir(&overlay)
        .args(["--project", "graph.json", "--listFilesOnly"])
        .output()
        .map_err(|e| format!("running tsc (set TSC to its full path): {e}"))?;
    if !listing.status.success() {
        return Err(format!(
            "module discovery failed\n{}{}",
            String::from_utf8_lossy(&listing.stdout),
            String::from_utf8_lossy(&listing.stderr)
        )
        .into());
    }
    let mut native = BTreeSet::new();
    let mut scripts = BTreeSet::new();
    let mut found = false;
    for file in std::str::from_utf8(&listing.stdout)?.lines() {
        let path = Path::new(file);
        if path == script {
            found = true;
            continue;
        }
        if path.parent() != Some(dir) && path.parent() != Some(overlay.as_path()) {
            return Err(format!("executable imports must be sibling files, found {file}").into());
        }
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or("expected a module name")?;
        let stem = name
            .strip_suffix(".d.lsrk.ts")
            .or_else(|| name.strip_suffix(".ts"))
            .filter(|s| module_name(s))
            .ok_or_else(|| format!("unsupported script dependency {file}"))?;
        if stem == entry {
            return Err(format!("entry and imported module share the name {stem}").into());
        }
        // Respect resolution when both foo.ts and foo.lsrk exist. Bare
        // ./foo resolves to the real TS file. Only an overlay hit selects K.
        if path.parent() == Some(overlay.as_path()) {
            if !candidates.contains(stem) {
                return Err(format!("unknown K module {stem}").into());
            }
            native.insert(stem.to_owned());
        } else {
            let local = dir.join(format!("{stem}.ts"));
            if path != local || path.canonicalize()? != local {
                return Err(format!("expected local TypeScript source {file}").into());
            }
            scripts.insert(stem.to_owned());
            fs::copy(path, out.join(name))?;
        }
    }
    if let Some(name) = native.intersection(&scripts).next() {
        return Err(
            format!("both {name}.ts and {name}.lsrk are imported under the same name").into(),
        );
    }
    if !found {
        return Err("tsc did not list the entry module".into());
    }
    fs::copy(&script, out.join(format!("{entry}.ts")))?;
    Ok(native.into_iter().collect())
}

pub(super) fn script_name(path: &Path) -> Result<&str> {
    let name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|n| module_name(n))
        .ok_or("expected simple TypeScript entry filename")?;
    Ok(name)
}
