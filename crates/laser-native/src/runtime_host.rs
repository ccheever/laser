// @ref LLP 0001.002#91-capabilities-as-values — only standalone main receives host authority
mod host {
    use super::E_prelude_FsError as Error;
    use std::path::{Path, PathBuf};
    fn io(e: std::io::Error) -> Error {
        match e.kind() {
            std::io::ErrorKind::NotFound => Error::NotFound,
            std::io::ErrorKind::PermissionDenied => Error::Denied,
            std::io::ErrorKind::AlreadyExists => Error::Exists,
            std::io::ErrorKind::NotADirectory => Error::NotADirectory,
            _ => Error::Io(e.to_string()),
        }
    }
    pub fn read_dir(path: &String) -> Result<String, Error> {
        if !Path::new(path).is_absolute() { return Err(Error::Escapes); }
        let path = std::fs::canonicalize(path).map_err(io)?;
        if !path.is_dir() { return Err(Error::NotADirectory); }
        Ok(path.to_string_lossy().into_owned())
    }
    fn relative(name: &str) -> Result<String, Error> {
        if name.starts_with('/') || name.contains('\0') || name.contains('\\') { return Err(Error::Escapes); }
        let mut parts = vec![];
        for part in name.split('/') {
            match part {
                "" | "." => {},
                ".." => if parts.pop().is_none() { return Err(Error::Escapes); },
                _ => parts.push(part),
            }
        }
        Ok(parts.join("/"))
    }
    fn anchored(base: &Path, target: &Path) -> Result<PathBuf, Error> {
        let resolved = if target.exists() {
            std::fs::canonicalize(target).map_err(io)?
        } else {
            let parent = target.parent().ok_or(Error::Escapes)?;
            std::fs::canonicalize(parent).map_err(io)?.join(target.file_name().ok_or(Error::Escapes)?)
        };
        if resolved.starts_with(base) { Ok(resolved) } else { Err(Error::Escapes) }
    }
    pub fn read(base: &String, name: &String) -> Result<Vec<u8>, Error> {
        let relative = relative(name)?;
        let target = if relative.is_empty() { base.clone() } else { format!("{}/{relative}", base.trim_end_matches('/')) };
        std::fs::read(anchored(Path::new(base), Path::new(&target))?).map_err(io)
    }
}
