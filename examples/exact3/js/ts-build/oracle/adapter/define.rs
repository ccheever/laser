use crate::{BuildError, BuildMode};
use ts_k_ffi::define::ffi as k;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PublicEnv(Vec<u8>);
impl PublicEnv {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn insert(
        &mut self,
        key: impl Into<String>,
        value: impl Into<String>,
    ) -> Result<(), BuildError> {
        let (key, value) = (key.into(), value.into());
        let mut out = vec![0; self.0.len() + 3 + 128 + 2 + 6 * value.len().min(4096)];
        let n = k::ts_insert(&self.0, key.as_bytes(), value.as_bytes(), &mut out).unwrap();
        if n < 0 {
            let mut error = [0; 160];
            let count = k::ts_env_error(n, &mut error).unwrap() as usize;
            assert!(count > 0);
            return Err(BuildError::new(
                "contract-ts-public-env",
                std::str::from_utf8(&error[..count]).unwrap(),
            ));
        }
        out.truncate(n as usize);
        self.0 = out;
        Ok(())
    }
    pub fn try_from_pairs<K: Into<String>, V: Into<String>>(
        pairs: impl IntoIterator<Item = (K, V)>,
    ) -> Result<Self, BuildError> {
        pairs.into_iter().try_fold(Self::new(), |mut env, (k, v)| {
            env.insert(k, v)?;
            Ok(env)
        })
    }
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        let mut p = 0;
        std::iter::from_fn(move || {
            let range = k::ts_key(&self.0, p).unwrap();
            if range == 0 {
                return None;
            }
            let start = p as usize + 3;
            p = (range >> 32) as u32;
            Some(std::str::from_utf8(&self.0[start..start + range as u32 as usize]).unwrap())
        })
    }
}
pub fn define_args(mode: BuildMode, public_env: &PublicEnv) -> Vec<String> {
    let mut buf = vec![0; 43 + public_env.0.len() * 6];
    let n = k::ts_define(
        &public_env.0,
        matches!(mode, BuildMode::Development { .. }),
        &mut buf,
    )
    .unwrap();
    std::str::from_utf8(&buf[..usize::try_from(n).unwrap()])
        .unwrap()
        .split('\0')
        .map(str::to_owned)
        .collect()
}
