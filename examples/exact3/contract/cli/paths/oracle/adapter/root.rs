//! SDK checkout discovery through K host requests.
use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

// Process-lifetime backing for K's publish-once request.
static ROOT: OnceLock<PathBuf> = OnceLock::new();

/// Borrow the published SDK checkout or the compiled library fallback.
pub fn sdk_root() -> &'static Path {
    let root = ROOT.get().map(PathBuf::as_path);
    let fallback = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    [Some(fallback), root][cli_k::cli_sdk_root(root.is_some()).unwrap() as usize].unwrap()
}

/// Find and publish the executable checkout, returning K’s refusal on failure.
pub fn find_for_executable() -> Result<(), String> {
    let mut state = [0; 5];
    let mut path = Vec::new();
    let mut dst = Vec::new();
    let mut named = None::<OsString>;
    let mut cwd = None::<PathBuf>;
    let mut manifest = None::<OsString>;
    let mut exe = None::<PathBuf>;
    let mut ok = false;
    loop {
        let action = cli_k::cli_find_for_executable(
            ok,
            named.as_deref().unwrap_or_default().as_bytes(),
            cwd.as_deref()
                .unwrap_or_else(|| Path::new(""))
                .as_os_str()
                .as_bytes(),
            manifest.as_deref().unwrap_or_default().as_bytes(),
            exe.as_deref()
                .unwrap_or_else(|| Path::new(""))
                .as_os_str()
                .as_bytes(),
            &mut state,
            &mut path,
            &mut dst,
        )
        .expect("K root trap");
        let bytes = &dst[..state[2] as usize];
        match action {
            -1 => {
                path.resize(path.len().max(64) * 2, 0);
                dst.resize(path.len() * 3 + 128, 0);
            }
            1 => {
                named = std::env::var_os("EXACT_ROOT");
                ok = named.is_some();
            }
            2 => {
                cwd = std::env::current_dir().ok();
                ok = cwd.is_some();
            }
            3 | 7 | 8 => {
                ok = Path::new(OsStr::from_bytes(bytes)).is_file();
            }
            4 => {
                manifest = std::env::var_os("CARGO_MANIFEST_DIR");
                ok = manifest.is_some();
            }
            5 => {
                exe = std::env::current_exe().ok();
                ok = exe.is_some();
            }
            6 => {
                exe = std::fs::canonicalize(exe.take().unwrap()).ok();
                ok = exe.is_some();
            }
            9 => {
                let _ = ROOT.set(PathBuf::from(OsString::from_vec(bytes.to_vec())));
                return Ok(());
            }
            10 => return Err(String::from_utf8(bytes.to_vec()).unwrap()),
            _ => panic!("invalid K root request {action}"),
        }
    }
}
