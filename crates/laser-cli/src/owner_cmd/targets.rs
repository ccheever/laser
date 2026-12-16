//! @ref LLP 0043.033.000#one-build-route — an explicit owner target
//! must select exactly one builder, artifact kind and verification route.
use crate::Target;
use std::collections::BTreeSet;
use std::path::Path;

pub(crate) fn validate(args: &[String], target: Target) -> Result<(), &'static str> {
    let wasm = target == Target::Wasm32;
    let mut seen = BTreeSet::new();
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        let (key, takes_value) = match arg.as_str() {
            "--owner" | "--target" => (arg.as_str(), true),
            s if s.starts_with("--target=") => ("--target", false),
            "--release" | "--dev" => ("mode", false),
            "--lean" | "--tier1-only" => ("verification", false),
            "--force-all-checks" | "--json" => (arg.as_str(), false),
            "--emit-abi" | "--static-lib" | "--symbol-prefix" if !wasm => (arg.as_str(), true),
            s if !wasm && s.starts_with("--symbol-prefix=") => ("--symbol-prefix", false),
            "--guard-sums" | "--guard-loops" if !wasm => (arg.as_str(), false),
            "--paged" if !wasm => ("--paged", false),
            "-o" | "--out" if wasm => ("-o", true),
            s if !s.starts_with('-') && s.ends_with(".lsrk") => ("file", false),
            _ => return Err("unsupported option or input for this owner target"),
        };
        if !seen.insert(key) {
            return Err("duplicate or conflicting owner build option");
        }
        if takes_value {
            let value = it
                .next()
                .filter(|s| !s.is_empty() && !s.starts_with('-'))
                .ok_or("missing owner build argument")?;
            if key == "-o" && Path::new(value).extension().is_none_or(|ext| ext != "wasm") {
                return Err("Wasm owner output must end in .wasm");
            }
        }
    }
    if !seen.contains("file") || !seen.contains("--owner") {
        return Err("expected build FILE.lsrk --owner Name");
    }
    if wasm && !seen.contains("-o") {
        return Err("Wasm owner build needs -o FILE.wasm");
    }
    if !wasm && !seen.contains("--emit-abi") {
        return Err("native owner build needs --emit-abi DIR");
    }
    Ok(())
}

pub(crate) fn owner_stem(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && !name.ends_with('-')
        && !name.eq_ignore_ascii_case("laser_rt")
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}
