use super::{forward, json};
use std::path::{Path, PathBuf};
pub const TARGET_SDK: u32 = 36;
pub fn root() -> Option<PathBuf> {
    let mut v = json!({"op":"root","os":std::env::consts::OS});
    loop {
        let answer = forward(v.clone());
        let Some(key) = answer.strip_prefix('?') else {
            return serde_json::from_str(&answer).unwrap();
        };
        let value = if key == "home" {
            std::env::home_dir()
        } else {
            std::env::var_os(key).map(PathBuf::from)
        };
        v[key] = json!(value);
    }
}
pub fn resolve_platform_jar(sdk: &Path, allow_newer: bool) -> Result<PathBuf, String> {
    let mut v = json!({"op":"jar","sdk":"","allow":allow_newer});
    loop {
        let answer = forward(v.clone());
        let Some(key) = answer.strip_prefix('?') else {
            return if answer.starts_with("platforms/") {
                Ok(sdk.join(answer))
            } else {
                Err(answer)
            };
        };
        if key == "platforms" {
            v["value"] = json!(std::fs::read_dir(sdk.join(key))
                .into_iter()
                .flatten()
                .flatten()
                .filter_map(|e| e.file_name().into_string().ok())
                .map(|s| json!([s, null]))
                .collect::<Vec<_>>());
        } else {
            let exists = sdk.join(key).is_file();
            if v.get("value").is_none() {
                v["exact"] = json!(exists);
            } else {
                let name = key.split('/').nth(1).unwrap();
                v["value"]
                    .as_array_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|r| r[0] == name)
                    .unwrap()[1] = json!(exists);
            }
        }
    }
}
