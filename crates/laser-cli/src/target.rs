//! @ref LLP 0041.004#one-decision-before-verification — one validated
//! selection feeds lowering, reporting and the actual output route.
use laser_ir::{IrModule, PointerWidth};
use laser_sunfish::{blake3_hex, SunfishCache};
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Target {
    Portable,
    Native(PointerWidth),
    Wasm32,
}

impl Target {
    pub fn width(self) -> Option<PointerWidth> {
        match self {
            Self::Portable => None,
            Self::Native(w) => Some(w),
            Self::Wasm32 => Some(PointerWidth::W32),
        }
    }

    pub fn parse(command: &str, args: &[String]) -> Result<Self, &'static str> {
        let mut target = Self::Portable;
        for (i, arg) in args.iter().enumerate() {
            let value = if arg == "--target" {
                args.get(i + 1).ok_or("missing --target value")?.as_str()
            } else if let Some(value) = arg.strip_prefix("--target=") {
                value
            } else {
                continue;
            };
            if target != Self::Portable {
                return Err("select exactly one --target");
            }
            target = match value {
                "wasm32" => Self::Wasm32,
                "native32" if usize::BITS == 32 => Self::Native(PointerWidth::W32),
                "native64" if usize::BITS == 64 => Self::Native(PointerWidth::W64),
                "native32" | "native64" => {
                    return Err("native width must match this compiler host")
                }
                _ => return Err("expected --target=wasm32, native32 or native64"),
            };
        }
        if target == Self::Portable {
            return Ok(target);
        }
        if command == "build" && args.iter().any(|a| a == "--owner") {
            crate::owner_cmd::targets::validate(args, target)?;
            return Ok(target);
        }
        if target == Self::Wasm32 && crate::thin_lto::requested(args) {
            return Err("--target=wasm32 cannot be combined with native --thin-lto");
        }
        let resource = command == "query"
            && matches!(args.first().map(String::as_str), Some("layout" | "effects"));
        if (!resource && !matches!(command, "check" | "verify" | "build" | "test"))
            || args.iter().any(|a| {
                matches!(
                    a.split('=').next().unwrap(),
                    "--asm"
                        | "--check-asm"
                        | "--exe"
                        | "--entry"
                        | "--buffers"
                        | "--owner"
                        | "--guard-sums"
                        | "--guard-loops"
                        | "--inline-records"
                        | "--prefix-output"
                        | "--thin-lto"
                        | "--k-modules"
                ) || a.starts_with("--paged")
            })
        {
            return Err("--target requires check, verify, build or native test on a source file");
        }
        let args = if resource { &args[1..] } else { args };
        let path = Path::new(crate::first_positional(args).ok_or("expected source file")?);
        // @ref LLP 0043.026.000#final-contract — the test driver diagnoses
        // each entry in order, including a bad path before a valid one.
        if command != "test" && (!matches!(
            path.extension().and_then(|v| v.to_str()),
            Some("lsrk" | "lsr")
        ) || path.is_dir())
        {
            return Err("--target requires a K or Beam entry file");
        }
        if target == Self::Wasm32 {
            if command == "test" {
                return Err("test runs a native driver, use build --target=wasm32");
            }
            if args.iter().any(|a| {
                matches!(
                    a.as_str(),
                    "--emit-abi" | "--emit-inline-header" | "--static-lib"
                )
            }) {
                return Err("wasm32 builds produce a Wasm module, not native artifacts");
            }
        } else if args.iter().any(|a| a.starts_with("--wasm-")) {
            return Err("Wasm options require --target=wasm32");
        }
        Ok(target)
    }
}

pub(crate) fn label(m: &IrModule, json: bool) -> String {
    if let Some(width) = m.pointer_width {
        let bits = width.bits();
        if json {
            return format!(r#","pointer_width":{bits}"#);
        }
        eprintln!("target-sized integers: {bits} bits");
    }
    String::new()
}

pub(crate) fn witness_keys(m: &IrModule, fallback: (&str, &str)) -> (String, String) {
    if m.pointer_width.is_none() {
        return (fallback.0.to_owned(), fallback.1.to_owned());
    }
    (
        SunfishCache::compute_normalized_ir_hash(m, &[]),
        blake3_hex(&SunfishCache::compute_lsri_bytes(m)),
    )
}
