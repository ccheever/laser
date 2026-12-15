use crate::ffi::*;
use std::io;
#[derive(Clone, Debug)]
pub struct WindowsPath {
    pub drive: u8,
    pub parts: Vec<String>,
}
fn status(code: u32) -> io::Result<()> {
    let text = match code {
        0 => return Ok(()),
        1 => "not a native filesystem name",
        2 => "filesystem name too long",
        3 => "path must be a fully qualified local drive path",
        4 => "path escapes its drive root",
        _ => "short output",
    };
    Err(io::Error::other(text))
}
impl WindowsPath {
    pub fn validate_component(s: &str) -> io::Result<()> {
        status(gr_windows_component(s.as_bytes()).unwrap())
    }
    pub fn parse(s: &str, norm: bool) -> io::Result<Self> {
        let mut buf = vec![0; s.len()];
        let r = gr_windows_path(s.as_bytes(), norm, &mut buf).unwrap();
        status((r >> 32) as u32)?;
        let text = std::str::from_utf8(&buf[3..r as usize]).unwrap();
        Ok(Self {
            drive: buf[0],
            parts: text.split_terminator('/').map(str::to_owned).collect(),
        })
    }
    pub fn spelling(&self) -> String {
        self.prefix(self.parts.len())
    }
    pub fn prefix(&self, n: usize) -> String {
        let mut parts = Vec::new();
        for part in &self.parts {
            parts.extend(part.bytes());
            parts.push(255);
        }
        let mut text = vec![0; parts.len().checked_add(4).unwrap()];
        let size = gr_public_prefix(
            self.drive,
            &parts,
            u64::try_from(n).unwrap(),
            false,
            &mut text,
        )
        .unwrap();
        assert_ne!(size, u32::MAX, "prefix out of bounds");
        text.truncate(size as usize);
        String::from_utf8(text).unwrap()
    }
    pub(crate) fn grant_components(self) -> Vec<String> {
        let mut drive = [0; 6];
        let n = gr_public_prefix(self.drive, &[], 0, true, &mut drive).unwrap();
        std::iter::once(
            std::str::from_utf8(&drive[..n as usize])
                .unwrap()
                .to_owned(),
        )
        .chain(self.parts)
        .collect()
    }
}
