use super::{
    k,
    limits::{low, width},
};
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
    &s[(r >> 32) as usize..low(r) as usize]
}
#[derive(Clone, Default)]
pub struct Keys {
    pub(super) values: Vec<u8>,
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
        let mut result = Self {
            values: vec![],
            dir,
        };
        let mut file = String::new();
        let mut step = 0;
        let mut ok = true;
        loop {
            step = low(k::ha_key_io(step, result.dir.is_some(), cfg!(unix), ok, false).unwrap());
            match step {
                1 => {
                    let read = std::fs::read_to_string(result.dir.as_ref().unwrap().join("keys"));
                    ok = read.is_ok();
                    file = read.unwrap_or_default();
                }
                2..=5 => {
                    let mut key = [0; 32];
                    let n = k::ha_name(step - 1, &mut key).unwrap() as usize;
                    let name = std::str::from_utf8(&key[..n]).unwrap();
                    let env = std::env::var(name);
                    ok = env.is_ok();
                    let env = env.unwrap_or_default();
                    let mut b = vec![0; file.len() + env.len()];
                    let size = k::ha_keys(file.as_bytes(), name.as_bytes(), env.as_bytes(), &mut b)
                        .unwrap();
                    assert_ne!(size, u32::MAX);
                    result.update(name, std::str::from_utf8(&b[..size as usize]).unwrap());
                }
                20 => break,
                _ => unreachable!(),
            }
        }
        result
    }
    fn update(&mut self, name: &str, v: &str) {
        let mut next = vec![0; width(self.values.len() + name.len() + v.len() + 10) as usize];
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
        persist(self.dir.as_deref(), name, value)
    }
}
pub fn write_line(dir: &Path, name: &str, value: &str) -> Result<(), String> {
    persist(Some(dir), name, value)
}
fn persist(dir: Option<&Path>, name: &str, value: &str) -> Result<(), String> {
    let disk = dir.is_some();
    let dir = dir.unwrap_or(Path::new(""));
    let path = dir.join("keys");
    let mut step = 10;
    let mut error = None;
    let mut f: Option<std::fs::File> = None;
    let mut bytes = Vec::new();
    loop {
        let request = k::ha_key_io(step, disk, cfg!(unix), error.is_none(), false).unwrap();
        step = low(request);
        let _mode = u32::try_from(request >> 32).unwrap();
        error = match step {
            11 => std::fs::create_dir_all(dir).err(),
            #[cfg(unix)]
            12 => std::fs::set_permissions(dir, std::fs::Permissions::from_mode(_mode)).err(),
            13 => {
                let read = std::fs::read_to_string(&path);
                let old = read.as_deref().unwrap_or("");
                bytes.resize(width(old.len() + name.len() + value.len() + 4) as usize, 0);
                let n = k::ha_write(
                    old.as_bytes(),
                    name.as_bytes(),
                    value.as_bytes(),
                    &mut bytes,
                )
                .unwrap();
                assert_ne!(n, u32::MAX);
                bytes.truncate(n as usize);
                read.err()
            }
            14 => {
                let mut opts = std::fs::OpenOptions::new();
                opts.write(true).create(true).truncate(true);
                #[cfg(unix)]
                opts.mode(_mode);
                opts.open(&path).map(|file| f = Some(file)).err()
            }
            #[cfg(unix)]
            15 => f
                .as_ref()
                .unwrap()
                .set_permissions(std::fs::Permissions::from_mode(_mode))
                .err(),
            16 => f.as_mut().unwrap().write_all(&bytes).err(),
            17..=19 => {
                drop(f.take());
                error
            }
            20 => return Ok(()),
            21 | 22 => {
                let p = if step == 21 { dir } else { &path }.to_string_lossy();
                let why = error.unwrap().to_string();
                let mut b = vec![0; p.len() + why.len() + 32];
                let n = k::ha_key_error(step, p.as_bytes(), why.as_bytes(), &mut b).unwrap();
                b.truncate(n as usize);
                return Err(String::from_utf8(b).unwrap());
            }
            _ => unreachable!(),
        }
    }
}
pub fn scrub(text: &str, secrets: &[String]) -> String {
    let mut keys = vec![];
    for s in secrets {
        super::encode(&super::Value::str(s), &mut keys);
    }
    let mut size = text.len().max(16);
    loop {
        let mut b = vec![0; size];
        let mut tmp = vec![0; size];
        let n = k::ha_redactions(text.as_bytes(), &keys, &mut tmp, &mut b).unwrap();
        if n != u32::MAX {
            b.truncate(n as usize);
            return String::from_utf8(b).unwrap();
        }
        size = super::grow(size) as usize;
    }
}
