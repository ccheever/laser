use std::path::{Path, PathBuf};

pub fn destination(p: &Path) -> std::io::Result<PathBuf> {
    directories::canonical_destination(p)
}

pub fn under(app: &Path, dir: &Path) -> bool {
    directories::under_session_root(app, dir)
}

pub fn ignore(root: &Path) -> std::io::Result<()> {
    directories::ignore_session_root(root)
}

pub fn root_and_digest(app: &Path, bytes: &[u8]) -> PathBuf {
    app.join(".exact")
        .join(format!("{:08x}", digest(0, bytes) as u32))
}

pub fn socket_at(p: &Path) -> PathBuf {
    directories::socket_at(p)
}

pub fn hash_name(p: &[u8]) -> String {
    format!("{:08x}", digest(0, p) as u32)
}
