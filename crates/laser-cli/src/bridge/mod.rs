//! Experimental closed graph. TypeScript imports the native kernel. An optional
//! K caller imports TypeScript. No VM dependency enters the ordinary compiler.
mod check;
pub(crate) use check::check_program;
mod generate;
mod graph;
mod kernels;
mod native;
mod records;
use native::NativeChecks;
mod schema;
use schema::{Buffers, Schema, Seal};
pub(crate) mod program;
mod signatures;
pub(crate) use signatures::format_k;
#[cfg(test)]
mod tests;

use laser_emit_c::{EmitOptions, emit::emit_script_caller};
use signatures::{Sig, app_module, script_api};
use std::{fs, path::Path, process::Command};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub(super) fn command(args: &[String]) -> i32 {
    let json = args.iter().any(|x| x == "--json");
    if let [dir, flag, expected, rest @ ..] = args {
        if flag == "--check" && (rest.is_empty() || rest == ["--json"]) {
            return match Seal::recheck(Path::new(dir), expected) {
                Ok(()) => {
                    if json {
                        println!("{}", r#"{"ok":true}"#);
                    } else {
                        println!("Bundle matches {expected}");
                    }
                    0
                }
                Err(e) => {
                    if json {
                        println!(r#"{{"ok":false,"error":{}}}"#, crate::jstr(&e.to_string()));
                    } else {
                        eprintln!("bundle check failed: {e}");
                    }
                    1
                }
            };
        }
    }
    match run(args) {
        Ok((api, mode, sealed)) => {
            let native = api.native;
            let script = api.scripts.len();
            let app = api.entries.len();
            let buffers = mode.name();
            let bundle = sealed
                .as_deref()
                .map(crate::jstr)
                .unwrap_or_else(|| "null".to_owned());
            if json {
                println!(
                    r#"{{"ok":true,"kernels":{native},"scripts":{script},"app":{app},"buffers":"{buffers}","bundle":{bundle}{}}}"#,
                    api.checks.field()
                );
            } else {
                println!(
                    "Generated {native} native exports, {script} script exports and {app} K entry points, {buffers} buffers (bundle {bundle})"
                );
            }
            0
        }
        Err(err) => {
            if json {
                println!(
                    r#"{{"ok":false,"error":{}}}"#,
                    super::jstr(&err.to_string())
                );
            } else {
                eprintln!("bridge failed: {err}");
            }
            1
        }
    }
}

fn run(args: &[String]) -> Result<(Api, Buffers, Option<String>)> {
    let usage = "laser bridge <dir> --out <new-dir> [--release] [--guard-sums] [--seal] [--buffers=snapshot|--buffers=loan] [--json]";
    let [dir, flag, out, rest @ ..] = args else {
        return Err(usage.into());
    };
    if flag != "--out"
        || dir.starts_with('-')
        || out.starts_with('-')
        || rest.iter().enumerate().any(|(i, x)| {
            !matches!(
                x.as_str(),
                "--release"
                    | "--guard-sums"
                    | "--json"
                    | "--seal"
                    | "--buffers=loan"
                    | "--buffers=snapshot"
            ) || rest[..i].contains(x)
        })
    {
        return Err(usage.into());
    }
    let mut modes = rest.iter().filter(|s| s.starts_with("--buffers="));
    let mode = modes
        .next()
        .map(|m| Buffers::parse(m))
        .transpose()?
        .unwrap_or_default();
    if modes.next().is_some() {
        return Err("choose one buffer mode".into());
    }
    let seal = rest.iter().any(|s| s == "--seal") || mode == Buffers::Loan;
    let out = Path::new(out);
    if out.file_name().is_none() || out.try_exists()? {
        return Err("choose a fresh output directory".into());
    }
    // Claim the directory exclusively, even when two builders race for it.
    // On failure only remove our own generated files.
    let dir = Path::new(dir);
    let app = dir.join("app.lsrk");
    let app = if app.try_exists()? {
        Some(fs::read_to_string(&app)?)
    } else {
        None
    };
    fs::create_dir(out)?;
    let result = prepare(
        &dir.join("main.ts"),
        app.as_deref().map(|src| ("app.lsrk", src)),
        None,
        out,
        rest.iter().any(|x| x == "--guard-sums"),
        mode,
    )
    .and_then(|graph| graph.emit(out, rest.iter().any(|x| x == "--release"), seal, false));
    let result = result.and_then(|(mut a, _)| {
        let bundle = a
            .runtime
            .take()
            .map(|id| {
                let seal = Seal::create(out, true, id)?;
                seal.check(out).map(str::to_owned)
            })
            .transpose()?;
        Ok((a, mode, bundle))
    });
    if result.is_err() {
        for name in [
            "kernel.ts",
            "kernel.d.lsrk.ts",
            "main.ts",
            "types/kernel.d.ts",
            "types/kernel.js",
            "types/main.d.ts",
            "types/main.js",
            "kernel.h",
            "laser_rt.h",
            "kernel.c",
            "kernel.o",
            "app.c",
            "app.o",
            "liblaser_bridge.a",
            "bridge.rs",
            "laser-api.json",
            "laser-bundle.json",
            "main.ibc",
        ] {
            let _ = fs::remove_file(out.join(name));
        }
        let _ = fs::remove_dir(out.join("types"));
        let _ = fs::remove_dir(out);
    }
    result
}

struct Api {
    checks: NativeChecks,
    runtime: Option<String>,
    native: usize,
    scripts: Vec<Sig>,
    entries: Vec<Sig>,
}

fn kernel_options(guard_sums: bool) -> EmitOptions {
    EmitOptions {
        symbol_prefix: "laser_kernel_".into(),
        // A proof checks a promise. Keep the same checks, including private
        // preconditions, even when the checker approved an unrelated helper.
        force_all_checks: !guard_sums,
        guard_sums,
        static_internal: true,
        ..Default::default()
    }
}

// @ref LLP 0034.002#checking-mixed-programs — typecheck the whole graph before
// emission. A check and a build must select exactly the same declarations.
struct CheckedGraph {
    api: Api,
    kernels: kernels::Kernels,
    caller: Option<laser_ir::IrModule>,
    imported: Vec<String>,
    schema: String,
    stem: String,
    guard_sums: bool,
    mode: Buffers,
}

fn prepare(
    script: &Path,
    caller: Option<(&str, &str)>,
    entry: Option<&str>,
    out: &Path,
    guard_sums: bool,
    mode: Buffers,
) -> Result<CheckedGraph> {
    let mut schema = Schema::default();
    let app = caller.map(|(name, src)| -> Result<_> {
        signatures::import(src).map_err(|e| check::in_file(name, e))?
            .ok_or_else(|| "expected a TypeScript import".into())
    }).transpose()?;
    let direct = app.as_ref().map_or(&[][..], |a| a.native.as_slice());
    let dir = script.parent().ok_or("missing script directory")?;
    let read = |p: &Path| fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()));
    let executable = entry.is_some();
    let stem = graph::script_name(script)?;
    let modules = if executable {
        graph::discover(script, out)?
    } else {
        fs::write(out.join("main.ts"), read(script)?)?;
        vec!["kernel".to_owned()]
    };
    let mut native = 0;
    let mut types = records::ModuleTypes::new();
    // Preflight the entire graph. A bad second module must leave no
    // generated binding or object for the first, even in raw bridge mode.
    let mut checks = NativeChecks::default();
    let mut kernels = kernels::prepare(dir, &modules, direct, executable, guard_sums, &mut checks)?;
    for root in &mut kernels.roots {
        let module = &root.stem;
        let tag = &root.tag;
        let api = &mut root.api;
        fs::write(
            out.join(format!("{module}.ts")),
            generate::typescript(api, module, tag),
        )?;
        fs::write(
            out.join(format!("{module}.d.lsrk.ts")),
            format!("export * from \"./{module}\";\n"),
        )?;
        for r in records::shapes(api) {
            types.insert((module.to_string(), r.name.clone()), r.clone());
        }
        schema.add(&format!("{module}.lsrk"), "kernel", api, mode);
        for export in api.iter_mut() {
            export.name.insert_str(0, tag);
        }
        native += api.len();
        if native > 32768 {
            return Err("too many native functions for Ibex3 dispatch".into());
        }
    }
    let tsc = Command::new(program::tsc())
        .current_dir(out)
        .args([
            "--strict",
            "--pretty",
            "false",
            "--typeRoots",
            "./__no_ambient_packages__",
            "--target",
            "es2022",
            "--module",
            "esnext",
            "--moduleResolution",
            "bundler",
            "--declaration",
            "--rootDir",
            ".",
            "--removeComments",
            "--outDir",
            "types",
            "--allowArbitraryExtensions",
        ])
        .arg(format!("{stem}.ts"))
        .output()
        .map_err(|e| format!("running tsc (set TSC to its full path): {e}"))?;
    if !tsc.status.success() {
        return Err(check::typescript(&tsc));
    }
    let selected = match (entry, &app) {
        (None, _) => None,
        (Some(_), Some(header)) => Some(header.script.names.clone()),
        (Some(name), None) => Some(vec![name]),
    };
    records::ScriptTypes::siblings(&out.join("types"), stem, &mut types)?;
    let scripts = script_api(
        &fs::read_to_string(out.join(format!("types/{stem}.d.ts")))?,
        selected.as_deref(),
        &types,
    )
    .map_err(|e| check::in_file(&format!("{stem}.ts"), e))?;
    signatures::check_js(
        &scripts,
        &fs::read_to_string(out.join(format!("types/{stem}.js")))?,
    )
    .map_err(|e| check::in_file(&format!("{stem}.ts"), e))?;
    if executable && app.is_none() {
        scripts[0].check_cli()?;
    }
    let (caller_ir, imported, entries) = if let (Some((name, _)), Some(header)) = (caller, app) {
        let (app, names, api) =
            app_module(&header, &scripts, entry, &kernels).map_err(|e| check::in_file(name, e))?;
        (Some(app), names, api)
    } else {
        (None, vec![], vec![])
    };
    schema.add(&format!("{stem}.ts"), "script", &scripts, mode);
    if let Some((module, _)) = caller {
        schema.add(module, "caller", &entries, mode);
    }
    let schema = schema.json(mode, &checks);
    Ok(CheckedGraph {
        api: Api {
            checks,
            runtime: None,
            native,
            scripts,
            entries,
        },
        kernels,
        caller: caller_ir,
        imported,
        schema,
        stem: stem.to_owned(),
        guard_sums,
        mode,
    })
}

impl CheckedGraph {
    fn emit(
        self,
        out: &Path,
        release: bool,
        sealed: bool,
        cache_mixed: bool,
    ) -> Result<(Api, laser_sunfish::bridge::Counts)> {
        let Self {
            mut api,
            kernels,
            caller,
            imported,
            schema,
            stem,
            guard_sums,
            mode,
        } = self;
        let scripts = &api.scripts;
        let entries = &api.entries;
        let opt = if release { "-O3" } else { "-O0" };
        let prefixes = kernels.prefixes();
        let caller = if let Some(app) = caller {
            let mut c = emit_script_caller(&app, signatures::SCRIPT, &prefixes)?;
            let callbacks = scripts.iter().filter(|s| imported.contains(&s.name));
            generate::check_layouts(
                &mut c,
                records::shapes(entries)
                    .chain(callbacks.flat_map(|s| records::shapes(std::slice::from_ref(s)))),
            );
            Some(c)
        } else {
            None
        };
        let (exports, counts) = kernels.emit(out, guard_sums, opt, caller, cache_mixed, &prefixes)?;
        fs::write(out.join("laser-api.json"), schema)?;
        api.runtime = sealed
            .then(|| program::bytecode(out, &stem, mode))
            .transpose()?;
        let mut host = generate::rust(&exports, scripts, &imported, entries);
        schema::bind(out, &mut host, mode, sealed)?;
        fs::write(out.join("bridge.rs"), host)?;
        Ok((api, counts))
    }
}
