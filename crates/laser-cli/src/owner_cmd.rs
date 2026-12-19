//! Standalone experimental K builds. Owner selection, assembly and loop guards
//! are absent from the ordinary Sunfish key. Never read or populate its objects.
use laser_emit_c::{EmitOptions, compile_c_to_object, emit_owner, is_valid_symbol_prefix};
use laser_ir::elaborate_k;
use crate::Target;
pub(crate) mod targets;
use laser_sunfish::{SunfishCache, blake3_hex};
use laser_verify::{CheckedModule, verify_module};
use std::fs;
use std::path::Path;
use std::process::{self, Command};

// Validate before dispatch to avoid silently ignoring a request in other modes.
// @ref LLP 0036.002#revised-trial-without-syntax — standalone Lean path only.
pub(crate) fn validate_experiment(args: &[String], flag: &str) -> Result<(), String> {
    let mut files = 0;
    let mut seen = std::collections::BTreeSet::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let key = match a.as_str() {
            "--inline-export" => return Err("--inline-export is not supported".into()),
            "--release" | "--lean" | "--json" | "--force-all-checks" => a.as_str(),
            "--checked-writer" if flag == "--borrowed-view" => "--checked-writer",
            "--asm" | "--check-asm" if flag == "--inline-record" => a.as_str(),
            "--storage" if matches!(flag, "--prove-asm" | "--portable-blocks") => {
                it.next().filter(|s| !s.starts_with('-') && s.ends_with(".lsrk") && Path::new(s).is_file())
                    .ok_or("--storage expects a sibling .lsrk file")?;
                "--storage"
            }
            "--value-calls" | "--group-no-builtins" if matches!(flag, "--prove-asm" | "--portable-blocks") => a.as_str(),
            "--open-calls" if flag == "--prove-asm" => a.as_str(),
            "--model-reference" if flag == "--prove-asm" => {
                it.next().filter(|s| !s.starts_with('-') && s.ends_with(".lsrk") && Path::new(s).is_file())
                    .ok_or("--model-reference expects a K entry file")?;
                a.as_str()
            }
            "--require-model-reference-id" if flag == "--prove-asm" => {
                it.next().filter(|s| s.len()==64 && s.bytes().all(|b| b.is_ascii_digit() || matches!(b,b'a'..=b'f')))
                    .ok_or("--require-model-reference-id expects 64 lowercase hex digits")?;
                a.as_str()
            }
            "--fixed-view" if flag == "--prove-asm" => {
                it.next().filter(|s| !s.is_empty() && !s.starts_with('-'))
                    .ok_or("--fixed-view expects module.function=N")?;
                a.as_str()
            }
            "--require-model-eq" if flag == "--prove-asm" => {
                it.next().filter(|s| !s.is_empty() && !s.starts_with('-'))
                    .ok_or("--require-model-eq expects module.left=module.right")?;
                a.as_str()
            }
            "--require-linked-entries" | "--require-linked-call" if matches!(flag, "--prove-asm" | "--portable-blocks") => {
                it.next().filter(|s| !s.is_empty() && !s.starts_with('-'))
                    .ok_or_else(|| format!("missing {a} argument"))?;
                a.as_str()
            }
            "--observe-values" if flag == "--prove-asm" => a.as_str(),
            "--commute-edits" if flag == "--prove-asm" => {
                it.next().filter(|s| !s.is_empty() && !s.starts_with('-'))
                    .ok_or("--commute-edits expects VIEW:N")?;
                a.as_str()
            }
            "--machine-entry" if flag == "--prove-asm" => {
                it.next().filter(|s| !s.starts_with('-') && s.ends_with(".lsrm") && Path::new(s).is_file())
                    .ok_or("--machine-entry expects an existing .lsrm file")?;
                a.as_str()
            }
            "--require-linked-fold" if flag == "--prove-asm" => {
                it.next().filter(|s| !s.is_empty() && !s.starts_with('-'))
                    .ok_or("--require-linked-fold expects zero=IMAGE or raw=IMAGE")?;
                a.as_str()
            }
            "--unroll-loop" if flag == "--prove-asm" => {
                it.next().filter(|s| !s.is_empty() && !s.starts_with('-'))
                    .ok_or("--unroll-loop expects module.function=width[+accumulator]")?;
                a.as_str()
            }
            "--inline-edge" if matches!(flag, "--prove-asm" | "--portable-blocks") => {
                it.next().filter(|s| !s.is_empty() && !s.starts_with('-'))
                    .ok_or("--inline-edge expects module.caller=module.callee pairs")?;
                a.as_str()
            }
            "--require-loop-words" if flag == "--prove-asm" => {
                crate::prove_asm::LoopWords::parse(it.next().ok_or("missing --require-loop-words argument")?)?;
                a.as_str()
            }
            "--codegen-group" | "--value-result" | "--require-object-leaf" | "--emit-caller"
                if flag == "--prove-asm" || flag == "--portable-blocks" && a != "--emit-caller" => {
                let list = it.next().ok_or_else(|| format!("{a} expects a list"))?;
                let mut names = std::collections::BTreeSet::new();
                for item in list.split(',') {
                    let qualified = if a == "--emit-caller" && args.iter().any(|s| s == "--model-reference")
                        && item.matches('.').count() == 2 {
                        item.strip_prefix("ref.").ok_or("expected ref.module.function")?
                    } else { item };
                    let valid = if a == "--codegen-group" {
                        is_valid_symbol_prefix(item)
                    } else {
                        qualified.split_once('.').is_some_and(|(m, f)| is_valid_symbol_prefix(m) && is_valid_symbol_prefix(f))
                    };
                    if !valid || !names.insert(item) {
                        return Err(format!("{a} invalid or repeated name {item:?}"));
                    }
                }
                if a == "--codegen-group" && names.len() < 2 {
                    return Err("--codegen-group needs at least two modules".into());
                }
                a.as_str()
            }
            "--asm-for" if flag == "--prove-asm" => {
                it.next().filter(|s| is_valid_symbol_prefix(s))
                    .ok_or("--asm-for expects one public operation")?;
                "--asm-for"
            }
            "--asm-only" if flag == "--prove-asm" => {
                let names = it.next().ok_or("--asm-only requires a list of function names")?;
                let mut unique = std::collections::BTreeSet::new();
                for name in names.split(',') {
                    let valid = name.split_once('.').map_or_else(|| is_valid_symbol_prefix(name),
                        |(m, f)| is_valid_symbol_prefix(m) && is_valid_symbol_prefix(f));
                    if !valid || !unique.insert(name) || unique.len() > 32 {
                        return Err("--asm-only expects 1–32 distinct names separated by commas".into());
                    }
                }
                "--asm-only"
            }
            "--inline-record" if flag == a || matches!(flag, "--prove-asm" | "--portable-blocks" | "--borrowed-view") => {
                it.next().filter(|name| is_valid_symbol_prefix(name))
                    .ok_or("--inline-record requires a function name")?;
                "--inline-record"
            }
            "--prefix-output" if flag == a => {
                it.next().filter(|name| is_valid_symbol_prefix(name))
                    .ok_or("--prefix-output requires a function name")?;
                "--prefix-output"
            }
            "--inline-records" | "--guard-ranges" if flag == "--prefix-output" => a.as_str(),
            _ if flag == "--prefix-output" && a.starts_with("--symbol-prefix") => {
                return Err("--prefix-output generates its own symbol prefix".into());
            }
            name if name == flag => name,
            "--emit-abi" | "--static-lib" | "--symbol-prefix" => {
                it.next()
                    .filter(|v| !v.is_empty() && !v.starts_with('-'))
                    .ok_or_else(|| format!("missing value for {a}"))?;
                a.as_str()
            }
            _ if a.starts_with("--symbol-prefix=") => "--symbol-prefix",
            _ if a.starts_with('-') => {
                return Err(format!("unsupported option {a} for {flag}"));
            }
            _ => {
                files += 1;
                if !a.ends_with(".lsrk") || !Path::new(a).is_file() {
                    return Err(format!("{flag} expects one .lsrk entry file"));
                }
                continue;
            }
        };
        if !seen.insert(key) {
            return Err(format!("duplicate {key}"));
        }
    }
    if seen.contains("--observe-values")
        && (!seen.contains("--machine-entry") || seen.contains("--commute-edits")) {
        return Err("--observe-values requires --machine-entry without --commute-edits".into());
    }
    if seen.contains("--commute-edits") && !seen.contains("--machine-entry") {
        return Err("--commute-edits requires --machine-entry".into());
    }
    if seen.contains("--machine-entry") && seen.iter().any(|&k| !matches!(k,
        "--machine-entry" | "--commute-edits" | "--observe-values" | "--prove-asm" | "--release" | "--emit-abi" | "--static-lib"
        | "--symbol-prefix" | "--json" | "--lean" | "--require-linked-entries"))
    {
        return Err("--machine-entry excludes other selection and transformation options".into());
    }
    if seen.contains("--asm-for") && seen.contains("--asm-only") {
        return Err("--asm-for and --asm-only are mutually exclusive".into());
    }
    if files != 1 || ![flag, "--release", "--emit-abi"].iter().all(|k| seen.contains(k)) {
        return Err(format!("use build <file.lsrk> --release {flag} --emit-abi DIR"));
    }
    if matches!(flag, "--thin-lto" | "--prove-asm" | "--portable-blocks") && !seen.contains("--static-lib") {
        return Err(format!("{flag} requires --static-lib DIR/libNAME.a"));
    }
    Ok(())
}

pub(crate) fn build(
    args: &[String],
    path: &str,
    symbol_prefix: String,
    lean: Option<&Path>,
    opt: &str,
    json: bool,
    target: Target,
) -> Result<(), String> {
    let value = |flag: &str| -> Result<Option<&str>, String> {
        let mut hits = args.iter().enumerate().filter(|(_, a)| a.as_str() == flag);
        let Some((i, _)) = hits.next() else {
            return Ok(None);
        };
        if hits.next().is_some() {
            return Err(format!("duplicate {flag}"));
        }
        args.get(i + 1)
            .filter(|v| !v.starts_with('-'))
            .map(|v| Some(v.as_str()))
            .ok_or_else(|| format!("missing value for {flag}"))
    };
    if args.iter().any(|a| a.starts_with("--owner=")) {
        return Err("use --owner Name".into());
    }
    let owner = value("--owner")?;
    let paged = args.iter().any(|a| a == "--paged");
    if args
        .iter()
        .any(|a| a.starts_with("--paged") && a != "--paged")
        || (paged
            && (owner.is_none() || args.iter().filter(|a| a.as_str() == "--paged").count() != 1))
    {
        return Err("use --paged once with --owner Name".into());
    }
    if paged
        && args.iter().any(|a| {
            a.starts_with('-')
                && !matches!(
                    a.as_str(),
                    "--paged"
                        | "--target"
                        | "--owner"
                        | "--emit-abi"
                        | "--static-lib"
                        | "--dev"
                        | "--release"
                        | "--force-all-checks"
                        | "--json"
                        | "--symbol-prefix"
                        | "--lean"
                        | "--tier1-only"
                )
                && !a.starts_with("--symbol-prefix=")
                && !a.starts_with("--target=")
        })
    {
        return Err("unsupported option for standalone paged owner".into());
    }
    let wasm = if target == Target::Wasm32 {
        Some(Path::new(value("-o")?.or(value("--out")?).ok_or("missing Wasm output")?))
    } else {
        None
    };
    let dir = match wasm {
        Some(out) => out.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new(".")),
        None => Path::new(value("--emit-abi")?.ok_or("missing --emit-abi directory")?),
    };
    let archive = value("--static-lib")?.map(Path::new);
    let module = Path::new(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("missing module name")?;
    if module == "laser_rt"
        || !path.ends_with(".lsrk")
        || !(is_valid_symbol_prefix(module) || (owner.is_some() && targets::owner_stem(module)))
        || owner.is_some_and(|name| !is_valid_symbol_prefix(name))
    {
        return Err("expected a named .lsrk module and valid identifiers".into());
    }
    if let Some(a) = archive
        && a.extension().and_then(|s| s.to_str()) != Some("a")
    {
        return Err("expected a .a static library".into());
    }
    let thin = if crate::thin_lto::requested(args) {
        Some(crate::thin_lto::Bundle::new(
            dir,
            archive.ok_or("missing --static-lib")?,
        )?)
    } else {
        None
    };
    let io = |e: std::io::Error| e.to_string();
    let src = fs::read_to_string(path).map_err(io)?;
    let asm = args.iter().any(|a| a == "--asm");
    let compare = args.iter().any(|a| a == "--check-asm");
    let native = asm || compare;
    if native
        && args.iter().any(|a| {
            a.starts_with('-')
                && !matches!(
                    a.as_str(),
                    "--asm"
                        | "--check-asm"
                        | "--inline-record"
                        | "--emit-abi"
                        | "--static-lib"
                        | "--dev"
                        | "--release"
                        | "--force-all-checks"
                        | "--json"
                        | "--symbol-prefix"
                )
                && !a.starts_with("--symbol-prefix=")
        })
    {
        return Err("assembly is host-only. Use --emit-abi without verification, owners, targets or loop guards".into());
    }
    let arch = if std::env::consts::ARCH == "aarch64" {
        "arm64"
    } else {
        std::env::consts::ARCH
    };
    let mut selected = None;
    let (beam, schema, variants, map) = if let Some(name) = owner
        && laser_syntax::compact::has_native_import(&src)
    {
        let (m, beam, schema, map) = laser_ir::load_k_owner(Path::new(path), &src, name)?;
        selected = Some(m);
        (beam, Some(schema), vec![], Some(map))
    } else if let Some(name) = owner {
        let (beam, schema) = laser_syntax::compact::host_owner(&src, name)?;
        (beam, Some(schema), vec![], None)
    } else {
        let (beam, variants, map) = laser_syntax::compact::lower_mapped(&src)?;
        (beam, None, variants, Some(map))
    };
    let output = value("--prefix-output")?;
    if output.is_some() && (lean.is_none() || native || !variants.is_empty() || owner.is_some()) {
        return Err("--prefix-output needs standalone portable K with Lean and no assembly alternatives".into());
    }
    let inline_records = args.iter().any(|a| a == "--inline-records");
    let named_record = value("--inline-record")?;
    if named_record.is_some() && !native && !variants.is_empty() {
        return Err("--inline-record excludes modules with assembly alternatives".into());
    }
    if inline_records && !variants.is_empty() {
        return Err("--inline-records excludes modules with assembly alternatives".into());
    }
    let mut asm_json = "null".to_string();
    if native {
        let mode = if compare { "differential" } else { "trusted" };
        let names = variants
            .iter()
            .filter(|v| v.arch() == arch)
            .map(|v| format!("\"{}\"", v.function()))
            .collect::<Vec<_>>()
            .join(",");
        asm_json = format!("{{\"target\":\"{arch}\",\"mode\":\"{mode}\",\"functions\":[{names}]}}");
    } else if !variants.is_empty() {
        eprintln!(
            "K: building portable bodies only. Select --asm or --check-asm for native alternatives."
        );
    }
    let mut m = selected.unwrap_or_else(|| elaborate_k(module, &beam, &[], target.width()).0);
    if m.has_errors() {
        return Err(m
            .diagnostics
            .iter()
            .map(|d| format!("{} {}", d.code, d.message))
            .collect::<Vec<_>>()
            .join("\n"));
    }
    if thin.is_some() && !m.functions.iter().any(|f| f.export_abi) {
        return Err("--thin-lto requires at least one exported function (pub or @export_abi)".into());
    }
    let parent = thin.as_ref().map_or(dir, |out| out.parent);
    fs::create_dir_all(parent).map_err(io)?;
    let scratch = parent.join(format!(".laser-owner-{}", process::id()));
    fs::create_dir(&scratch).map_err(io)?;
    let result = (|| -> Result<(), String> {
        let mut checked = None;
        let info = if native {
            "null".to_string()
        } else if let Some(bin) = lean {
            let hash = SunfishCache::compute_normalized_ir_hash(&m, &[]);
            let spec = if m.pointer_width.is_some() {
                blake3_hex(&SunfishCache::compute_lsri_bytes(&m))
            } else {
                blake3_hex(beam.as_bytes())
            };
            let proof = CheckedModule::check(
                &mut m, bin, &scratch.join("owner.lsrw"), &hash, &spec,
            )?;
            if !proof.failures().is_empty() {
                let report = crate::feedback::explain(proof.module(), map.as_ref(), proof.failures());
                return Err(format!("Lean certification failed\n{}", report.messages.join("\n")));
            }
            let mask = checked.insert(proof).mask();
            format!(
                "{{\"approved\":{},\"total\":{}}}",
                mask.approved_sites, mask.total_sites
            )
        } else {
            // Ordinary residuals retain runtime checks. Explicit certification
            // requests are stronger and must not be silently ignored.
            let report = verify_module(&mut m);
            if !report.certify_ok {
                return Err(format!(
                    "unmet certification request: {:?}",
                    report.repair_queue
                ));
            }
            "null".to_string()
        };
        // @ref LLP 0036.003#revised-boundary — prevent accidental linkage
        // of a spare-capacity wrapper to an ordinary or stale object.
        let ranges = args.iter().any(|a| a == "--guard-ranges");
        let prefix = output.map(|name| {
            let compiler = laser_sunfish::COMPILER_SRC_FINGERPRINT;
            let target = std::env::consts::ARCH;
            let os = std::env::consts::OS;
            let force = args.iter().any(|a| a == "--force-all-checks");
            let identity = format!(
                "prefix-v1|{compiler}|{target}|{os}|{opt}|{force}|{inline_records}|{ranges}|{module}|{name}|{src}"
            );
            format!("laser_prefix_v1_{}_", blake3_hex(identity.as_bytes()))
        });
        let symbol_prefix = prefix.clone().unwrap_or(symbol_prefix);
        let opts = EmitOptions {
            symbol_prefix,
            guard_sums: args.iter().any(|a| a == "--guard-sums"),
            guard_loops: args.iter().any(|a| a == "--guard-loops"),
            force_all_checks: args.iter().any(|a| a == "--force-all-checks"),
            ..Default::default()
        };
        if let Some(out) = wasm {
            let name = owner.ok_or("missing Wasm owner")?;
            let host = schema.as_ref().ok_or("missing checked owner schema")?;
            let unit = laser_emit_c::emit_wasm_owner(&m, host, name, opts.force_all_checks)?;
            let build = laser_emit_c::WasmBuildOptions {
                exports: unit.exports,
                ld_args: vec!["--export-memory".into()],
                strip: opt == "-O3",
                custom_sections: vec![("laser.owner".into(), unit.schema.into_bytes())],
            };
            let staged = scratch.join("owner.wasm");
            let bytes = laser_emit_c::wasm::compile_storage_graph_to_wasm32(
                &unit.source, &[], &staged, opt, &build,
            )?;
            fs::rename(staged, out).map_err(io)?;
            if json {
                let width = crate::target::label(&m, true);
                let mode = if lean.is_some() { "lean4" } else { "tier1-only" };
                println!(
                    r#"{{"ok":true,"target":"wasm32","module":"{module}","owner":"{name}","wasm_bytes":{bytes},"out":{},"verification_mode":"{mode}","lean_ir":{info},"checks_emitted":{},"checks_elided":{}{width}}}"#,
                    crate::jstr(&out.display().to_string()), unit.checks_emitted, unit.checks_elided
                );
            } else {
                println!("built {module} owner {name} (wasm32, {bytes} bytes) in {}", out.display());
            }
            return Ok(());
        }
        let mut view_json = None;
        let mut record_hints = None;
        let mut clauses = Vec::new();
        let bundle = if args.iter().any(|a| a == "--borrowed-view") {
            // @ref LLP 0046.040.002.001#revised-boundary — include only
            // the methods named by K. All private calls use portable bodies.
            let proof = checked.as_ref().ok_or("borrowed views require Lean")?;
            let writer = args.iter().any(|a| a == "--checked-writer");
            let (bundle, prefix) = laser_emit_c::emit_borrowed_view(proof, opts, named_record, writer)?;
            record_hints = named_record.map(|f| vec![f.to_string()]);
            let (predicate, methods) = proof.module().borrowed_methods().map_err(|e| e.message)?;
            let methods = methods.iter().map(|f| crate::jstr(&f.name)).collect::<Vec<_>>().join(",");
            view_json = Some(format!(
                r#"{{"validator":{},"methods":[{methods}],"checked_writer":{writer},"private_prefix":"{prefix}","trust":"generated Rust and C","native_step_bound":null,"dispatch":"portable"}}"#,
                crate::jstr(&predicate.name)
            ));
            bundle
        } else if let Some(name) = output {
            let proof = checked.as_ref().ok_or("output requires a checked module")?;
            let (bundle, hints) = laser_emit_c::emit_checked_output_prefix(
                proof, name, opts, inline_records, ranges,
            ).map_err(|e| crate::feedback::output_error(module, map.as_ref(), e))?;
            let f = proof.module().functions.iter().find(|f| f.name == name)
                .ok_or("missing checked entry")?;
            clauses.extend(1..=f.ensures.len());
            if inline_records { record_hints = Some(hints); }
            bundle
        } else if native {
            // @ref LLP 0046.021#revision — never let a hint dispatch
            // around the native validator or its all-checks policy.
            record_hints = named_record.map(|name| vec![name.to_string()]);
            laser_emit_c::emit_assembly_with_record(&m, &variants, arch, compare, opts, named_record)?
        } else if let Some(name) = named_record {
            record_hints = Some(vec![name.to_string()]);
            laser_emit_c::emit_named_record(&m, name, opts)?
        } else if inline_records {
            let (bundle, hints) = laser_emit_c::emit_inline_records(&m, opts);
            record_hints = Some(hints);
            bundle
        } else if let Some(schema) = schema {
            if paged {
                laser_emit_c::emit_paged_owner(&m, &schema, opts)?
            } else {
                emit_owner(&m, &schema, opts)?
            }
        } else {
            laser_emit_c::try_emit_module(&m, opts)?
        };
        let object = scratch.join(format!("{module}.o"));
        if thin.is_some() {
            laser_emit_c::compile_c_to_thin_lto(&bundle.c_source, &object)?;
        } else {
            compile_c_to_object(&bundle.c_source, &object, opt, false)?;
        }
        let mode = if native {
            "trusted-assembly"
        } else if lean.is_some() {
            "lean4"
        } else {
            "tier1-only"
        };
        let provenance = match mode {
            "lean4" => "Lean mask for portable IR only. Native optimization remains trusted.",
            "trusted-assembly" => "UNVERIFIED host assembly",
            _ => "UNVERIFIED --tier1-only",
        };
        let thin_banner = thin.as_ref().map(crate::thin_lto::Bundle::provenance);
        let provenance = thin_banner.as_deref().unwrap_or(provenance);
        for (ext, data) in [
            ("c", &bundle.c_source),
            ("h", &bundle.c_header),
            ("rs", &bundle.rust_ffi),
        ] {
            let path = scratch.join(format!("{module}.{ext}"));
            if native {
                // Assembly supplies its own per-mode warning as the first line.
                fs::write(path, data).map_err(io)?;
            } else {
                fs::write(path, format!("// {provenance}\n{data}")).map_err(io)?;
            }
        }
        fs::write(scratch.join("laser_rt.h"), laser_emit_c::LASER_RT_H).map_err(io)?;
        // Validate Rust identifiers, private types and layout assertions before publication.
        let checked = Command::new("rustc")
            .args([
                "--edition=2024",
                "--crate-name",
                "laser_owner",
                "--crate-type=lib",
                "--emit=metadata",
            ])
            .arg(scratch.join(format!("{module}.rs")))
            .arg("-o")
            .arg(scratch.join("owner.rmeta"))
            .output()
            .map_err(io)?;
        if !checked.status.success() {
            return Err(format!(
                "Rust binding failed to compile: {}",
                String::from_utf8_lossy(&checked.stderr)
            ));
        }
        if let Some(out) = &thin {
            out.publish(&scratch, module, &object)?;
        } else {
            if let Some(output) = archive {
                let parent = output
                    .parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .unwrap_or(Path::new("."));
                fs::create_dir_all(parent).map_err(io)?;
                let staging = parent.join(format!(".laser-archive-{}", process::id()));
                fs::create_dir(&staging).map_err(io)?;
                let temp = staging.join("lib.a");
                let result = laser_emit_c::cc_driver::native_archive(&temp)
                    .arg(&object)
                    .status()
                    .map_err(io)
                    .and_then(|s| {
                        if s.success() {
                            fs::rename(&temp, output).map_err(io)
                        } else {
                            Err(format!("ar failed: {s}"))
                        }
                    });
                let _ = fs::remove_dir_all(staging);
                result?;
            }
            fs::rename(scratch.join("laser_rt.h"), dir.join("laser_rt.h")).map_err(io)?;
            for ext in ["c", "h", "rs"] {
                let file = format!("{module}.{ext}");
                fs::rename(scratch.join(&file), dir.join(&file)).map_err(io)?;
            }
        }
        if json {
            let mut format = thin
                .as_ref()
                .map(crate::thin_lto::Bundle::json)
                .unwrap_or_default();
            if let Some(view) = view_json {
                format.push_str(&format!(",\"borrowed_view\":{view}"));
            }
            if let Some(hints) = record_hints {
                format.push_str(&format!(",\"trusted_inline_record_hints\":{hints:?}"));
            }
            if let (Some(name), Some(prefix)) = (output, prefix.as_ref()) {
                format.push_str(&format!(
                    ",\"trusted_output\":{{\"function\":\"{name}\",\"guard\":\"checked-prefix-v1\",\"symbol_prefix\":\"{prefix}\",\"guard_ranges\":{ranges},\"proved_ensures\":{clauses:?},\"range_sites\":{:?}}}", bundle.range_sites
                ));
            }
            format.push_str(&crate::target::label(&m, true));
            let owner = owner.map_or_else(|| "null".into(), |name| format!("\"{name}\""));
            println!(
                "{{\"module\":\"{module}\"{format},\"owner\":{owner},\"paged\":{paged},\"verification_mode\":\"{mode}\",\"assembly\":{asm_json},\"lean_ir\":{info},\"checks_emitted\":{},\"checks_elided\":{},\"backend_guarded_loops\":{},\"backend_guarded_checks\":{},\"backend_bounded_remainders\":{},\"backend_guarded_sums\":{},\"trusted_opt\":{{\"validated_pair_sites\":{:?},\"new_alias_assumptions\":0}}}}",
                bundle.checks_emitted,
                bundle.checks_elided,
                bundle.guarded_loops,
                bundle.guarded_checks,
                bundle.bounded_remainders,
                bundle.guarded_sums,
                bundle.validated_pairs
            );
        } else {
            if let Some(view) = view_json {
                println!("borrowed view {view}");
            }
            if native {
                println!("selected assembly {asm_json}");
            }
            if let Some(hints) = record_hints {
                println!("trusted private record hints: {hints:?}");
            }
            if let (Some(name), Some(prefix)) = (output, prefix.as_ref()) {
                println!("trusted checked output {name} with prefix {prefix}");
                if !clauses.is_empty() {
                    println!("{name} proved ensures {clauses:?}");
                }
            }
            let suffix = owner.map_or_else(String::new, |name| format!(" owner {name}"));
            if thin.is_some() {
                println!("ThinLTO bitcode. Use a compatible LLVM linker or omit --thin-lto for native objects.");
            }
            println!("built {module}{suffix} in {}", dir.display());
        }
        Ok(())
    })();
    let _ = fs::remove_dir_all(scratch);
    result
}
