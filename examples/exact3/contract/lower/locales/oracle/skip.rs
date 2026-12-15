// Compiled only in the private comparison fixture. An omitted ABI call
// returns its type's default without invoking K or writing output.
use std::sync::LazyLock;
static SKIP: LazyLock<Option<String>> = LazyLock::new(|| std::env::var("CL_SKIP").ok());
static CALLS: LazyLock<Option<std::path::PathBuf>> =
    LazyLock::new(|| std::env::var_os("CL_CALLS").map(Into::into));

pub fn invoke<T: Default>(key: &str, f: impl FnOnce() -> T) -> T {
    if SKIP.as_deref() == Some(key) {
        eprintln!("omitted {key}");
        return T::default();
    }
    let value = f();
    if let Some(dir) = CALLS.as_ref() {
        let path = dir.join(key);
        if !path.exists() {
            std::fs::write(path, []).unwrap();
        }
    }
    value
}
