use super::k;
#[cfg(unix)]
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::{
    io::Write,
    path::{Path, PathBuf},
};
pub const NAMES: [&str; 4] = [
    "OPENROUTER_API_KEY",
    "ANTHROPIC_API_KEY",
    "OPENAI_API_KEY",
    "OLLAMA_HOST",
];
pub fn var_for(s: &str) -> Option<&'static str> {
    let i = k::ha_provider(s.as_bytes()).unwrap();
    if i == 0 {
        return None;
    }
    let mut b = [0; 32];
    let n = k::ha_name(i, &mut b).unwrap();
    NAMES
        .iter()
        .copied()
        .find(|x| x.as_bytes() == &b[..n as usize])
}
pub fn default_dir() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    let mut b = vec![0; home.len() + 32];
    let n = k::ha_dir(home.as_encoded_bytes(), &mut b).unwrap();
    if n == 0 {
        return None;
    }
    b.truncate(n as usize);
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        Some(std::ffi::OsString::from_vec(b).into())
    }
    #[cfg(not(unix))]
    {
        Some(String::from_utf8_lossy(&b).as_ref().into())
    }
}
pub(super) fn trim(s: &str) -> &str {
    let r = k::ha_trim(s.as_bytes()).unwrap();
    &s[(r >> 32) as usize..r as u32 as usize]
}
#[derive(Clone, Default)]
pub struct Keys {
    values: Vec<u8>,
    dir: Option<PathBuf>,
}
impl std::fmt::Debug for Keys {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Keys")
            .field("names", &self.project(true))
            .finish()
    }
}
impl Keys {
    pub fn load(dir: Option<PathBuf>) -> Self {
        let file = dir
            .as_ref()
            .and_then(|d| std::fs::read_to_string(d.join("keys")).ok())
            .unwrap_or_default();
        let mut result = Self {
            values: vec![],
            dir,
        };
        for name in NAMES {
            let env = std::env::var(name).unwrap_or_default();
            let mut b = vec![0; file.len() + env.len()];
            let n = k::ha_keys(file.as_bytes(), name.as_bytes(), env.as_bytes(), &mut b).unwrap();
            if n > 0 {
                b.truncate(n as usize);
                result.update(name, std::str::from_utf8(&b).unwrap());
            }
        }
        result
    }
    fn update(&mut self, name: &str, v: &str) {
        let mut next = vec![0; self.values.len() + name.len() + v.len() + 10];
        let n = k::ha_update(&self.values, name.as_bytes(), v.as_bytes(), &mut next).unwrap();
        assert_ne!(n, u32::MAX);
        next.truncate(n as usize);
        self.values = next;
    }
    fn project(&self, names: bool) -> Vec<String> {
        let mut b = vec![0; self.values.len() + 2];
        let n = k::ha_list(&self.values, names, &mut b).unwrap();
        let super::Value::List(items) = super::read(&mut &b[..n as usize]) else {
            unreachable!()
        };
        items
            .iter()
            .map(|x| x.as_str().unwrap().to_string())
            .collect()
    }
    pub fn has(&self, k: &str) -> bool {
        k::ha_has(&self.values, k.as_bytes()).unwrap()
    }
    pub fn secrets(&self) -> Vec<String> {
        self.project(false)
    }
    pub fn set(&mut self, name: &str, v: &str) -> Result<(), String> {
        let value = trim(v);
        self.update(name, value);
        if let Some(dir) = &self.dir {
            write_line(dir, name, value)?
        }
        Ok(())
    }
}
pub fn write_line(dir: &Path, name: &str, value: &str) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    #[cfg(unix)]
    let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
    let path = dir.join("keys");
    let old = std::fs::read_to_string(&path).unwrap_or_default();
    let mut b = vec![0; old.len() + name.len() + value.len() + 4];
    let n = k::ha_write(old.as_bytes(), name.as_bytes(), value.as_bytes(), &mut b).unwrap();
    let err = |e| format!("cannot write {}: {e}", path.display());
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    opts.mode(0o600);
    let mut f = opts.open(&path).map_err(err)?;
    #[cfg(unix)]
    f.set_permissions(std::fs::Permissions::from_mode(0o600))
        .map_err(err)?;
    f.write_all(&b[..n as usize]).map_err(err)
}
pub fn scrub(text: &str, secrets: &[String]) -> String {
    let mut s = text.to_owned();
    for key in secrets {
        let mut b = vec![0; 10 * s.len()];
        let n = k::ha_scrub(s.as_bytes(), key.as_bytes(), &mut b).unwrap();
        b.truncate(n as usize);
        s = String::from_utf8(b).unwrap()
    }
    s
}
