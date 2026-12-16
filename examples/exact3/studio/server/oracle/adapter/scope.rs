// Keep tests byte-identical while redirecting their one hardcoded root.
#[cfg(test)]
macro_rules! format {
    ($fmt:literal, $($args:tt)*) => {{
        let value=std::format!($fmt,$($args)*);
        if $fmt == "/tmp/exss-{name}-{}" {
            std::env::temp_dir().join(&value[5..]).display().to_string()
        } else {value}
    }};
    ($($args:tt)*) => { std::format!($($args)*) };
}
#[path="main.rs"] mod original;
fn main(){}
