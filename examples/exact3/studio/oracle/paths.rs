// Redirect only the two scratch prefixes used by these tests. Retain
// the name and process id. The test source files remain byte-identical.
#[cfg(test)]
macro_rules! format {
    ($fmt:literal, $($args:tt)*) => {{
        let formatted = std::format!($fmt, $($args)*);
        if $fmt.starts_with("/tmp/exs") {
            std::env::temp_dir().join(&formatted[5..]).display().to_string()
        } else { formatted }
    }};
    ($($args:tt)*) => { std::format!($($args)*) };
}
