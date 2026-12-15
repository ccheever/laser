use crate::tags::AttrTarget;
use exact_kernel_style::StyleId;

/// Borrow the target of the ordinal selected by K.
pub fn lookup(name: &str) -> Option<AttrTarget> {
    let i = cl_ffi::cl_style_names_lookup(name.as_bytes()).unwrap();
    // A dependent test must actually reach the K implementation.
    static FIRST: std::sync::Once = std::sync::Once::new();
    FIRST.call_once(|| {
        if let Some(path) = std::env::var_os("CL_LOOKUP_TRACE") {
            std::fs::write(path, b"cl_style_names_lookup").unwrap();
        }
    });
    STYLE_NAMES.get(i as usize).map(|row| row.2.clone())
}

/// The matched rename in the static spelling table.
pub fn renamed_token(value: &str, rows: &[StyleId]) -> Option<(&'static str, &'static str)> {
    let ids: Vec<_> = rows.iter().map(|id| *id as u8).collect();
    let i = cl_ffi::cl_style_names_renamed_token(value.as_bytes(), &ids).unwrap();
    RENAMED_TOKENS.get(i as usize).copied()
}

pub(crate) fn press_refusal(rows: &[StyleId], n: f64, name: &str) -> Option<String> {
    let ids: Vec<_> = rows.iter().map(|id| *id as u8).collect();
    let mut dst = vec![0; name.len() + 128];
    let size = cl_ffi::cl_press_refusal(&ids, n, name.as_bytes(), &mut dst).unwrap();
    (size != 0).then(|| String::from_utf8(dst[..size as usize].to_vec()).unwrap())
}
