use std::io;
include!(env!("K_BINDINGS"));
pub fn validate_name(s: &str) -> io::Result<()> {
    match efs_validate_name(s.as_bytes()).unwrap() {
        0 => Ok(()),
        2 => Err(io::Error::other("filesystem name too long")),
        _ => Err(io::Error::other("not a relative filesystem name")),
    }
}
pub fn known_entry(attributes: u32, tag: u32) -> bool {
    efs_open_known(attributes, tag).unwrap() != 0
}
pub fn open_known<T>(
    file: T,
    attributes: u32,
    tag: u32,
    reopen: impl FnOnce(&T) -> io::Result<T>,
) -> io::Result<T> {
    match efs_open_known(attributes, tag).unwrap() {
        1 => Ok(file),
        2 => reopen(&file),
        _ => Err(io::Error::other(
            "known-folder entries cannot be name surrogates",
        )),
    }
}
#[derive(Debug)]
pub struct NativePath {
    pub drive: u8,
    pub parts: Vec<String>,
}
impl NativePath {
    pub fn parse(path: &str, normalize: bool) -> io::Result<Self> {
        let mut buf = vec![0; path.len()];
        let n = efs_windows_path(path.as_bytes(), normalize, &mut buf).unwrap();
        let kind = (n >> 32) as u32;
        if kind != 0 {
            return Err(io::Error::other(match kind {
                2 => "filesystem name too long",
                3 => "path must be a fully qualified local drive path",
                4 => "path escapes its drive root",
                6 => "native filesystem names cannot contain controls",
                _ => "not a relative filesystem name",
            }));
        }
        let parts = std::str::from_utf8(&buf[3..n as usize])
            .unwrap()
            .split_terminator('/')
            .map(str::to_owned)
            .collect();
        Ok(Self {
            drive: buf[0],
            parts,
        })
    }
    pub fn grant_components(self) -> Vec<String> {
        let spelling = format!("{}:/{}", self.drive as char, self.parts.join("/"));
        let mut dst = vec![0; spelling.len() + 3];
        let n = efs_grant_components(spelling.as_bytes(), &mut dst).unwrap();
        std::str::from_utf8(&dst[..n as usize])
            .unwrap()
            .split('\0')
            .map(str::to_owned)
            .collect()
    }
}
#[cfg(test)]
include!(env!("WIN_CASES"));
