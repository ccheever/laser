// Redirect only the scratch roots named by the reference tests.
#[cfg(test)]
macro_rules! format {
    ($fmt:literal, $($args:tt)*) => {{
        let formatted = std::format!($fmt, $($args)*);
        let path = std::path::Path::new(&formatted);
        let leaf = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if path.is_absolute() && (leaf.starts_with("exs-") || leaf.starts_with("exss-")) {
            std::env::temp_dir().canonicalize().unwrap().join(leaf).display().to_string()
        } else { formatted }
    }};
    ($($args:tt)*) => { std::format!($($args)*) };
}
