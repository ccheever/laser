//! `laser build` (native, `--lean`, `--emit-abi`, `--emit-inline-header`, `--target=wasm32`)
//! (`LLP 0020.000 §1.1`). Split out of `main.rs` to stay cleanly under 1,050 LOC.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{self, Command};
use std::time::Instant;

use laser_emit_c::{emit_module, EmitOptions};
use laser_ir::{elaborate_source, load_program_dir_with_std, load_program_from_disk_with_std};
use laser_sunfish::SunfishCache;
use laser_verify::{
    apply_lean_mask_fail_closed, build_module_lsrw, find_lean_check_bin, run_lean_check,
    verify_module,
};

use crate::{file_has_imports, first_positional, jstr, load_module, std_dir_arg};

pub(crate) fn cmd_build(args: &[String], json: bool) -> i32 {
    let Some(path) = first_positional(args) else {
        eprintln!(
            "usage: laser build <file.lsr|dir> [--dev|--release] [--emit-abi <dir>] [--static-lib <lib.a>] [--json]"
        );
        return 2;
    };
    let release = args.iter().any(|a| a == "--release");
    let opt_flag = if release { "-O3" } else { "-O0" };
    let target_wasm32 = args.iter().any(|a| a == "--target=wasm32")
        || args.windows(2).any(|w| w[0] == "--target" && w[1] == "wasm32");
    let out_file = args
        .windows(2)
        .find(|w| w[0] == "-o" || w[0] == "--out")
        .map(|w| PathBuf::from(&w[1]));
    let use_lean = args.iter().any(|a| a == "--lean");
    let lean_bin = if use_lean {
        match find_lean_check_bin() {
            Some(b) => Some(b),
            None => {
                eprintln!("error: `laser-lean-check` binary not found (build via `cd lean/LaserCheck && lake build`)");
                return 2;
            }
        }
    } else {
        None
    };
    let emit_abi_dir = args
        .windows(2)
        .find(|w| w[0] == "--emit-abi")
        .map(|w| PathBuf::from(&w[1]));
    let emit_inline_hdr = args
        .windows(2)
        .find(|w| w[0] == "--emit-inline-header")
        .map(|w| PathBuf::from(&w[1]));
    let static_lib_out = args
        .windows(2)
        .find(|w| w[0] == "--static-lib")
        .map(|w| PathBuf::from(&w[1]));

    let t0 = Instant::now();
    let cache = match SunfishCache::open_default() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };

    let std_dir = std_dir_arg(args);
    let p = Path::new(path);
    let is_multi = p.is_dir() || file_has_imports(p);
    if is_multi {
        return cmd_build_program(
            p,
            std_dir.as_deref(),
            &cache,
            opt_flag,
            emit_abi_dir,
            static_lib_out,
            lean_bin.as_deref(),
            json,
            t0,
        );
    }

    let (name, src) = match load_module(path) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let mut m = elaborate_source(&name, &src);
    if m.has_errors() {
        for d in &m.diagnostics {
            eprintln!("[{}] {}", d.code, d.message);
        }
        return 1;
    }
    if target_wasm32 {
        let lean_info = if let Some(lb) = lean_bin.as_deref() {
            let (lsrw, total_sites) = build_module_lsrw(&m, "wasm_ir", "wasm_spec");
            let lsrw_tmp = env::temp_dir().join(format!("laser_wasm_{}.lsrw", process::id()));
            if let Err(e) = fs::write(&lsrw_tmp, &lsrw) {
                eprintln!("failed to write temp .lsrw: {e}");
                return 2;
            }
            let mask = match run_lean_check(lb, &lsrw_tmp, total_sites, None) {
                Ok(mk) => mk,
                Err(e) => {
                    let _ = fs::remove_file(&lsrw_tmp);
                    eprintln!("{e}");
                    return 1;
                }
            };
            let _ = fs::remove_file(&lsrw_tmp);
            if let Err(e) = apply_lean_mask_fail_closed(&mut m, &mask) {
                eprintln!("SiteId bijection error: {e}");
                return 1;
            }
            Some(mask)
        } else {
            let _ = verify_module(&mut m);
            None
        };
        let bundle = emit_module(
            &m,
            EmitOptions {
                force_all_checks: false,
                static_internal: false,
                header_inline: false,
                ..EmitOptions::default()
            },
        );
        let wasm_out = out_file.unwrap_or_else(|| PathBuf::from(format!("{name}.wasm")));
        match laser_emit_c::compile_c_to_wasm32(&bundle.c_source, &wasm_out, opt_flag, release) {
            Ok(nbytes) => {
                let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
                let lean_tag = lean_info
                    .as_ref()
                    .map(|mk| format!(", LEAN {}/{}", mk.approved_sites, mk.total_sites))
                    .unwrap_or_default();
                if json {
                    println!(
                        "{{\"ok\":true,\"target\":\"wasm32\",\"module\":{},\"opt\":{},\"wasm_bytes\":{nbytes},\"out\":{},\"elapsed_ms\":{:.3}}}",
                        jstr(&name),
                        jstr(opt_flag),
                        jstr(&wasm_out.display().to_string()),
                        elapsed_ms,
                    );
                } else {
                    println!(
                        "built {} (wasm32 freestanding, {opt_flag}, {nbytes} bytes, {:.2} ms, elided={}, emitted={}{lean_tag})\n  wasm: {}",
                        name,
                        elapsed_ms,
                        bundle.checks_elided,
                        bundle.checks_emitted,
                        wasm_out.display(),
                    );
                }
                return 0;
            }
            Err(e) => {
                eprintln!("{e}");
                return 1;
            }
        }
    }
    let (art, lean_info) = if let Some(lb) = lean_bin.as_deref() {
        match cache.build_module_object_lean(&mut m, &[], opt_flag, false, lb) {
            Ok((a, mk)) => (a, Some(mk)),
            Err(e) => {
                eprintln!("{e}");
                return 1;
            }
        }
    } else {
        match cache.build_module_object(&mut m, &[], opt_flag, false) {
            Ok(a) => (a, None),
            Err(e) => {
                eprintln!("{e}");
                return 1;
            }
        }
    };
    if let Some(lib_path) = &static_lib_out {
        if let Some(parent) = lib_path.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = fs::create_dir_all(parent);
            }
        }
        let _ = fs::remove_file(lib_path);
        let status = Command::new("ar")
            .arg("rcsD")
            .arg(lib_path)
            .arg(&art.obj_path)
            .status();
        match status {
            Ok(st) if st.success() => {}
            Ok(st) => {
                eprintln!("ar rcsD failed ({st})");
                return 1;
            }
            Err(e) => {
                eprintln!("failed to spawn ar: {e}");
                return 1;
            }
        }
    }
    if let Some(hdr_path) = emit_inline_hdr {
        if art.cache_hit && lean_info.is_none() {
            let _ = verify_module(&mut m);
        }
        let bundle = emit_module(
            &m,
            EmitOptions {
                force_all_checks: false,
                static_internal: true,
                header_inline: true,
                ..EmitOptions::default()
            },
        );
        if let Some(parent) = hdr_path.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = fs::create_dir_all(parent);
            }
        }
        let _ = fs::write(&hdr_path, &bundle.c_source);
    }
    if let Some(dir) = emit_abi_dir {
        if art.cache_hit && lean_info.is_none() {
            let _ = verify_module(&mut m);
        }
        let bundle = emit_module(
            &m,
            EmitOptions {
                external_rt_h: true,
                ..EmitOptions::default()
            },
        );
        let _ = fs::create_dir_all(&dir);
        let _ = fs::write(dir.join("laser_rt.h"), laser_emit_c::LASER_RT_H);
        let _ = fs::write(dir.join(format!("{name}.h")), &bundle.c_header);
        let _ = fs::write(dir.join(format!("{name}.rs")), &bundle.rust_ffi);
        let _ = fs::write(dir.join(format!("{name}.c")), &bundle.c_source);
    }
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
    if json {
        let lean_json = lean_info
            .as_ref()
            .map(|mk| format!(",\"lean_approved\":{},\"lean_total\":{}", mk.approved_sites, mk.total_sites))
            .unwrap_or_default();
        println!(
            "{{\"ok\":true,\"module\":{},\"opt\":{},\"cache_hit\":{},\"elapsed_ms\":{:.3},\"lsri_hash\":{},\"ir_hash\":{},\"obj_hash\":{},\"obj_path\":{},\"checks_elided\":{},\"checks_emitted\":{},\"cache_bytes\":{}{lean_json}}}",
            jstr(&art.module_name),
            jstr(opt_flag),
            art.cache_hit,
            elapsed_ms,
            jstr(&art.lsri_hash),
            jstr(&art.ir_hash),
            jstr(&art.obj_hash),
            jstr(&art.obj_path.display().to_string()),
            art.checks_elided,
            art.checks_emitted,
            cache.total_cache_bytes(),
        );
    } else {
        let lean_tag = lean_info
            .as_ref()
            .map(|mk| format!(", LEAN {}/{}", mk.approved_sites, mk.total_sites))
            .unwrap_or_default();
        println!(
            "built {} ({opt_flag}, {}, {:.2} ms, elided={}, emitted={}, cache={} KiB{lean_tag})\n  obj: {}",
            art.module_name,
            if art.cache_hit { "CAS HIT" } else { "compiled" },
            elapsed_ms,
            art.checks_elided,
            art.checks_emitted,
            cache.total_cache_bytes() / 1024,
            art.obj_path.display()
        );
    }
    0
}

fn cmd_build_program(
    entry_or_dir: &Path,
    std_dir: Option<&Path>,
    cache: &SunfishCache,
    opt_flag: &str,
    emit_abi_dir: Option<PathBuf>,
    static_lib_out: Option<PathBuf>,
    lean_bin: Option<&Path>,
    json: bool,
    t0: Instant,
) -> i32 {
    let mut prog = if entry_or_dir.is_dir() {
        match load_program_dir_with_std(entry_or_dir, std_dir) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("{e}");
                return 2;
            }
        }
    } else {
        match load_program_from_disk_with_std(entry_or_dir, std_dir) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("{e}");
                return 2;
            }
        }
    };
    if prog.has_errors() {
        for d in &prog.diagnostics {
            eprintln!("[{}] {}", d.code, d.message);
        }
        for m in &prog.modules {
            for d in &m.diagnostics {
                eprintln!("{}: [{}] {}", m.name, d.code, d.message);
            }
        }
        return 1;
    }
    let mut lean_approved_total = 0u32;
    let mut lean_sites_total = 0u32;
    let arts = if let Some(lb) = lean_bin {
        let mut lsri_map: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
        let mut out = Vec::with_capacity(prog.modules.len());
        for m in &mut prog.modules {
            let mut dep_hashes: Vec<(String, String)> = m
                .imported_fns
                .iter()
                .map(|im| im.module.clone())
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .filter_map(|mp| lsri_map.get(&mp).map(|h| (mp, h.clone())))
                .collect();
            dep_hashes.sort();
            match cache.build_module_object_lean(m, &dep_hashes, opt_flag, false, lb) {
                Ok((a, mk)) => {
                    lsri_map.insert(m.name.clone(), a.lsri_hash.clone());
                    lean_approved_total += mk.approved_sites;
                    lean_sites_total += mk.total_sites;
                    out.push(a);
                }
                Err(e) => {
                    eprintln!("{e}");
                    return 1;
                }
            }
        }
        out
    } else {
        match cache.build_program(&mut prog, opt_flag, false) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("{e}");
                return 1;
            }
        }
    };
    if let Some(lib_path) = &static_lib_out {
        if let Some(parent) = lib_path.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = fs::create_dir_all(parent);
            }
        }
        let _ = fs::remove_file(lib_path);
        let mut cmd = Command::new("ar");
        cmd.arg("rcsD").arg(lib_path);
        for a in &arts {
            cmd.arg(&a.obj_path);
        }
        match cmd.status() {
            Ok(st) if st.success() => {}
            Ok(st) => {
                eprintln!("ar rcsD failed ({st})");
                return 1;
            }
            Err(e) => {
                eprintln!("failed to spawn ar: {e}");
                return 1;
            }
        }
    }
    if let Some(out_dir) = emit_abi_dir {
        let _ = fs::create_dir_all(&out_dir);
        let _ = fs::write(out_dir.join("laser_rt.h"), laser_emit_c::LASER_RT_H);
        for (m, a) in prog.modules.iter_mut().zip(arts.iter()) {
            if a.cache_hit && lean_bin.is_none() {
                let _ = verify_module(m);
            }
            let bundle = emit_module(
                m,
                EmitOptions {
                    external_rt_h: true,
                    ..EmitOptions::default()
                },
            );
            let _ = fs::write(out_dir.join(format!("{}.h", m.name)), &bundle.c_header);
            let _ = fs::write(out_dir.join(format!("{}.rs", m.name)), &bundle.rust_ffi);
            let _ = fs::write(out_dir.join(format!("{}.c", m.name)), &bundle.c_source);
        }
    }
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let hits = arts.iter().filter(|a| a.cache_hit).count();
    let elided: u32 = arts.iter().map(|a| a.checks_elided).sum();
    let emitted: u32 = arts.iter().map(|a| a.checks_emitted).sum();
    if json {
        let lean_json = if lean_bin.is_some() {
            format!(",\"lean_approved\":{lean_approved_total},\"lean_total\":{lean_sites_total}")
        } else {
            String::new()
        };
        println!(
            "{{\"ok\":true,\"modules\":{},\"cache_hits\":{},\"opt\":{},\"elapsed_ms\":{:.3},\"checks_elided\":{},\"checks_emitted\":{},\"cache_bytes\":{}{lean_json}}}",
            arts.len(),
            hits,
            jstr(opt_flag),
            elapsed_ms,
            elided,
            emitted,
            cache.total_cache_bytes(),
        );
    } else {
        let lean_tag = if lean_bin.is_some() {
            format!(", LEAN {lean_approved_total}/{lean_sites_total}")
        } else {
            String::new()
        };
        println!(
            "built {} modules ({opt_flag}, {hits}/{} CAS hits, {:.2} ms, elided={elided}, emitted={emitted}, cache={} KiB{lean_tag})",
            arts.len(),
            arts.len(),
            elapsed_ms,
            cache.total_cache_bytes() / 1024,
        );
        for a in &arts {
            println!(
                "  {}: {} (lsri={}.., elided={}, emitted={})",
                a.module_name,
                if a.cache_hit { "CAS HIT" } else { "compiled" },
                &a.lsri_hash[..12],
                a.checks_elided,
                a.checks_emitted,
            );
        }
    }
    0
}
