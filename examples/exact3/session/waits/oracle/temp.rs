// Some test setups hard-code /tmp even when TMPDIR is set. Keep their
// unique suffixes. Only these test path literals get a different root.
#[cfg(test)]
macro_rules! format {
    ($fmt:literal $($args:tt)*) => {{
        let formatted = std::format!($fmt $($args)*);
        match $fmt {
            "/tmp/exs-{name}-{}" | "/tmp/exs-state-{name}-{}" |
            "/tmp/exact-leases-{}-{}" | "/tmp/exact-lease-expiry-{}" |
            "/tmp/ex-lease-app-{}" => std::env::temp_dir()
                .join(&formatted[5..]).to_str().unwrap().to_owned(),
            _ => formatted,
        }
    }};
    ($($tokens:tt)*) => { std::format!($($tokens)*) };
}
