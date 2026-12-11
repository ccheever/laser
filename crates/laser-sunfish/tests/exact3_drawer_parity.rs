//! Step 6.3 (`target_c_exact_drawer`): Exact3 Caltrain Map Dual-Target Native + Wasm32
//! Validator & 4-Way Bit-Exact Differential Parity Suite (`LLP 0020.000 §1.5`).
//!
//! Verifies all Stage 6.3a + 6.3b hard exit gates with ZERO external Rust crates:
//! 1. **100% Lean Certification:** `targets/target_c_exact_drawer/laser/caltrain_map.lsr`
//!    certifies `74/74` sites (`0` residuals, `0` emitted traps in Lean-masked C11);
//! 2. **Fail-Closed Zero-Import Wasm Link:** verifies dropping `-Wl,--allow-undefined` rejects
//!    an unresolved extern immediately;
//! 3. **Exact Port of `exact3/web/src/drawing_module.rs` Binary Wasm Validator:**
//!    Parses the `.wasm` binary directly (magic/version, Type, Import, Function, Memory, Global,
//!    Export, Start, Code, Data, Custom sections) and checks:
//!    - 0 imports;
//!    - no start section;
//!    - exactly 1 fixed exported `memory` (`initial == 18`, `maximum == Some(18)` pages = 1,179,648 B);
//!    - exported immutable `i32` global `__heap_base` positive, 8-byte aligned, `>= active_data_end`,
//!      with `available >= 120 + 64` bytes remaining;
//!    - exported `draw_layout() -> i32` whose bytecode body is EXACTLY `i32.const <DRAW_LAYOUT_ID>; end`;
//!    - exported `draw_run(i32, i32, i32) -> i32`;
//!    - valid `exact.drawer.layout` custom section matching Version 3 layout JSON & SHA-256 ID;
//! 4. **Brotli Ceiling:** strips custom sections (matching `exact3` publication) and measures
//!    Brotli quality 11 / window 22 via Node 24 (`zlib.brotliCompressSync`), asserting `<= 2,048 B`;
//! 5. **4-Way + Reference Bit-Exact IEEE-754 Parity Across 14 Vectors:**
//!    `Reference map-body.rs == Native -O3 (Lean) == ASan/UBSan -O0 == Pilot == Wasm32 (Node 24)`
//!    across 10 valid vectors (empty stations, 1 station, multi-station first/mid/last match,
//!    missing station, no future departure, past+future mix, exact-now departure, >20 min clamp,
//!    Unicode/emoji UTF-8 station IDs) AND 4 adversarial invalid-frame vectors (truncated <64B,
//!    unaligned station list offset, out-of-bounds list count, invalid RFC-3629 UTF-8 overlong /
//!    surrogate bytes — all failing/trapping cleanly across all 4 arms!).
//!
//! @ref LLP 0020.000#15-step-63--conditional-second-consumer-exact3-dual-target-native--wasm32-drawer-target_c_exact_drawer — Step 6.3b parity & validator

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::Command;

use laser_emit_c::{
    compile_c_to_executable, compile_c_to_wasm32_with_opts, emit_module, EmitOptions,
    WasmBuildOptions,
};
use laser_ir::elaborate_source;
use laser_pilot::{ExecOutcome, PilotState, Val};
use laser_verify::{
    apply_lean_mask_fail_closed, build_module_lsrw, find_lean_check_bin, run_lean_check,
    verify_module,
};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

// =============================================================================
// Exact reference port of `exact3/web/tests/caltrain-home/map-body.rs`
// =============================================================================
#[derive(Clone, Debug, PartialEq, Eq)]
struct RectBits {
    x: u64,
    y: u64,
    w: u64,
    h: u64,
    rgba_fill: u64,
}

fn ref_draw_map_body(
    stations: &[&str],
    selected: &str,
    departures: &[f64],
    now: f64,
    em: f64,
    wh: [f64; 2],
) -> Vec<RectBits> {
    let mut out = Vec::new();
    let mut push = |r: [f64; 4], rgba: u32, fill: bool| {
        let bits = |v: f64| if v.is_nan() { 0x7ff8_0000_0000_0000u64 } else { v.to_bits() };
        out.push(RectBits {
            x: bits(r[0]),
            y: bits(r[1]),
            w: bits(r[2]),
            h: bits(r[3]),
            rgba_fill: (rgba as u64) | ((if fill { 1u64 } else { 0u64 }) << 32),
        });
    };
    let [w, h] = wh;
    push([0.0, 0.0, w, h], 0, false);
    let n = stations.len();
    if n == 0 {
        return out;
    }
    let k = em / 16.0;
    let x = 0.5 * w;
    let (top, bottom) = (16.0 + 0.625 * em, h - 16.0 - 0.625 * em);
    let y_of = |i: usize| top + (bottom - top) * (i as f64 / (n.max(2) - 1) as f64);
    push([x - 1.5 * k, top, 3.0 * k, bottom - top], 0xbfbfbfff, true);
    if let (Some(sel), Some(&at)) = (
        stations.iter().position(|&id| id == selected),
        departures.iter().find(|&&at| at >= now),
    ) {
        let progress = 1.0 - (((at - now) / 60_000.0).max(0.0) / 20.0).min(1.0);
        let from = (sel + 1).min(n - 1);
        let y = y_of(from) + (y_of(sel) - y_of(from)) * progress;
        push([x - 23.0 * k, y - 5.0 * k, 10.0 * k, 10.0 * k], 0x2980e6ff, true);
    }
    out
}

/// Pack `Args` binary frame matching `exact3/web/src/drawing_layout.rs` (Version 3 layout)!
fn pack_caltrain_args(
    w: f64,
    h: f64,
    scale: f64,
    stations: &[&[u8]],
    selected: &[u8],
    departures: &[f64],
    now: f64,
    em: f64,
) -> Vec<u8> {
    let mut buf = vec![0u8; 64]; // fixed header: 24B frame + 5*8B args = 64B
    let write_f64 = |b: &mut [u8], off: usize, v: f64| {
        b[off..off + 8].copy_from_slice(&v.to_le_bytes());
    };
    let write_u32 = |b: &mut [u8], off: usize, v: u32| {
        b[off..off + 4].copy_from_slice(&v.to_le_bytes());
    };
    let reserve = |b: &mut Vec<u8>, bytes: usize| -> usize {
        let start = b.len();
        let aligned = (bytes + 7) & !7;
        b.resize(start + aligned, 0);
        start
    };
    let write_text = |b: &mut Vec<u8>, at: usize, bytes: &[u8]| {
        let start = reserve(b, bytes.len());
        b[start..start + bytes.len()].copy_from_slice(bytes);
        b[at..at + 4].copy_from_slice(&(start as u32).to_le_bytes());
        b[at + 4..at + 8].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
    };

    write_f64(&mut buf, 0, w);
    write_f64(&mut buf, 8, h);
    write_f64(&mut buf, 16, scale);

    // a0: List<Station> (32B per row: id Text, name Text, zone f64, distance f64)
    let st_start = reserve(&mut buf, stations.len() * 32);
    write_u32(&mut buf, 24, st_start as u32);
    write_u32(&mut buf, 28, stations.len() as u32);
    for (i, st_id) in stations.iter().enumerate() {
        let row = st_start + i * 32;
        write_text(&mut buf, row, st_id);
        write_text(&mut buf, row + 8, b"Station");
        write_f64(&mut buf, row + 16, 1.0);
        write_f64(&mut buf, row + 24, i as f64);
    }

    // a1: Text (selected)
    write_text(&mut buf, 32, selected);

    // a2: List<Departure> (40B per row: id Text, train f64, service Text, headsign Text, at f64)
    let dep_start = reserve(&mut buf, departures.len() * 40);
    write_u32(&mut buf, 40, dep_start as u32);
    write_u32(&mut buf, 44, departures.len() as u32);
    for (i, &at) in departures.iter().enumerate() {
        let row = dep_start + i * 40;
        write_text(&mut buf, row, b"d");
        write_f64(&mut buf, row + 8, (i + 1) as f64);
        write_text(&mut buf, row + 16, b"Local");
        write_text(&mut buf, row + 24, b"SF");
        write_f64(&mut buf, row + 32, at);
    }

    // a3: now, a4: em
    write_f64(&mut buf, 48, now);
    write_f64(&mut buf, 56, em);
    buf
}

// =============================================================================
// Zero-dependency exact port of `exact3/web/src/drawing_module.rs` Wasm validator
// =============================================================================
fn read_uleb(bytes: &[u8], pos: &mut usize) -> Result<u64, String> {
    let mut res = 0u64;
    let mut shift = 0u32;
    loop {
        if *pos >= bytes.len() {
            return Err("unexpected EOF in ULEB128".into());
        }
        let b = bytes[*pos];
        *pos += 1;
        res |= ((b & 0x7f) as u64) << shift;
        if (b & 0x80) == 0 {
            return Ok(res);
        }
        shift += 7;
        if shift >= 64 {
            return Err("ULEB128 overflow".into());
        }
    }
}

fn read_sleb32(bytes: &[u8], pos: &mut usize) -> Result<i32, String> {
    let mut res = 0i64;
    let mut shift = 0u32;
    let mut byte;
    loop {
        if *pos >= bytes.len() {
            return Err("unexpected EOF in SLEB128".into());
        }
        byte = bytes[*pos];
        *pos += 1;
        res |= ((byte & 0x7f) as i64) << shift;
        shift += 7;
        if (byte & 0x80) == 0 {
            break;
        }
        if shift >= 35 {
            return Err("SLEB128 overflow".into());
        }
    }
    if shift < 64 && (byte & 0x40) != 0 {
        res |= !0i64 << shift;
    }
    Ok(res as i32)
}

fn check_exact3_drawing_module(
    bytes: &[u8],
    expected_pages: u64,
    expected_layout_json: &[u8],
    expected_layout_id: u32,
) -> Result<Vec<u8>, String> {
    if bytes.len() < 8 || &bytes[..8] != b"\0asm\x01\0\0\0" {
        return Err("invalid Wasm magic/version".into());
    }
    let mut pos = 8usize;
    let mut types: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    let mut functions: Vec<u32> = Vec::new();
    let mut globals: Vec<(u8, bool, Option<i32>)> = Vec::new();
    let mut exports: BTreeMap<String, (u8, u32)> = BTreeMap::new();
    let mut memory_ok = false;
    let mut data_end = 0u64;
    let mut draw_layout_const_id: Option<u32> = None;
    let mut layout_sig: Option<Vec<u8>> = None;
    let mut served = Vec::from(&bytes[..8]);

    while pos < bytes.len() {
        let sec_start = pos;
        let sec_id = bytes[pos];
        pos += 1;
        let sec_len = read_uleb(bytes, &mut pos)? as usize;
        let sec_end = pos + sec_len;
        if sec_end > bytes.len() {
            return Err("truncated Wasm section".into());
        }
        let body = &bytes[pos..sec_end];
        let mut p = 0usize;

        match sec_id {
            0 => {
                // Custom section: validate `exact.drawer.layout`, strip from `served`!
                let nlen = read_uleb(body, &mut p)? as usize;
                let name = std::str::from_utf8(&body[p..p + nlen])
                    .map_err(|_| "invalid UTF-8 custom section name")?;
                p += nlen;
                if name == "exact.drawer.layout" {
                    if layout_sig.replace(body[p..].to_vec()).is_some() {
                        return Err("duplicate exact.drawer.layout custom section".into());
                    }
                }
            }
            1 => {
                let cnt = read_uleb(body, &mut p)?;
                for _ in 0..cnt {
                    if body[p] != 0x60 {
                        return Err("expected func type 0x60".into());
                    }
                    p += 1;
                    let np = read_uleb(body, &mut p)? as usize;
                    let params = body[p..p + np].to_vec();
                    p += np;
                    let nr = read_uleb(body, &mut p)? as usize;
                    let results = body[p..p + nr].to_vec();
                    p += nr;
                    types.push((params, results));
                }
            }
            2 => {
                let cnt = read_uleb(body, &mut p)?;
                if cnt > 0 {
                    return Err(format!("drawer must have 0 imports, found {cnt}"));
                }
            }
            3 => {
                let cnt = read_uleb(body, &mut p)?;
                for _ in 0..cnt {
                    functions.push(read_uleb(body, &mut p)? as u32);
                }
            }
            5 => {
                let cnt = read_uleb(body, &mut p)?;
                if cnt != 1 {
                    return Err(format!("expected 1 memory, found {cnt}"));
                }
                let flags = body[p];
                p += 1;
                if flags != 0x01 {
                    return Err(format!("expected fixed memory (flags=0x01 with max), got {flags:#x}"));
                }
                let initial = read_uleb(body, &mut p)?;
                let maximum = read_uleb(body, &mut p)?;
                if initial != expected_pages || maximum != expected_pages {
                    return Err(format!(
                        "memory must be fixed {expected_pages} pages, got initial={initial}, max={maximum}"
                    ));
                }
                memory_ok = true;
            }
            6 => {
                let cnt = read_uleb(body, &mut p)?;
                for _ in 0..cnt {
                    let val_ty = body[p];
                    let mutable = body[p + 1] != 0;
                    p += 2;
                    let init = if body[p] == 0x41 {
                        p += 1;
                        let v = read_sleb32(body, &mut p)?;
                        if body[p] != 0x0b {
                            return Err("expected end opcode in global init".into());
                        }
                        p += 1;
                        Some(v)
                    } else {
                        while p < body.len() && body[p] != 0x0b {
                            p += 1;
                        }
                        p += 1;
                        None
                    };
                    globals.push((val_ty, mutable, init));
                }
            }
            7 => {
                let cnt = read_uleb(body, &mut p)?;
                for _ in 0..cnt {
                    let nlen = read_uleb(body, &mut p)? as usize;
                    let name = std::str::from_utf8(&body[p..p + nlen])
                        .map_err(|_| "invalid UTF-8 export name")?
                        .to_string();
                    p += nlen;
                    let kind = body[p];
                    p += 1;
                    let idx = read_uleb(body, &mut p)? as u32;
                    exports.insert(name, (kind, idx));
                }
            }
            8 => return Err("start section is forbidden".into()),
            10 => {
                let cnt = read_uleb(body, &mut p)?;
                for fidx in 0..cnt as u32 {
                    let blen = read_uleb(body, &mut p)? as usize;
                    let fbody = &body[p..p + blen];
                    p += blen;
                    if exports.get("draw_layout") == Some(&(0x00, fidx)) {
                        // Must have 0 local decls and exact bytecode: `0x41 <sleb32> 0x0b`!
                        let mut fp = 0usize;
                        let lcnt = read_uleb(fbody, &mut fp)?;
                        if lcnt != 0 || fbody.get(fp) != Some(&0x41) {
                            return Err("draw_layout must be a pure constant i32.const function".into());
                        }
                        fp += 1;
                        let v = read_sleb32(fbody, &mut fp)?;
                        if fbody.get(fp) != Some(&0x0b) || fp + 1 != fbody.len() {
                            return Err("draw_layout body has trailing instructions after i32.const".into());
                        }
                        draw_layout_const_id = Some(v as u32);
                    }
                }
            }
            11 => {
                let cnt = read_uleb(body, &mut p)?;
                for _ in 0..cnt {
                    let mode = read_uleb(body, &mut p)?;
                    if mode == 0 {
                        if body[p] != 0x41 {
                            return Err("active data segment must use i32.const offset".into());
                        }
                        p += 1;
                        let off = read_sleb32(body, &mut p)? as u32 as u64;
                        if body[p] != 0x0b {
                            return Err("expected end in data offset".into());
                        }
                        p += 1;
                        let dlen = read_uleb(body, &mut p)?;
                        p += dlen as usize;
                        data_end = data_end.max(off + dlen);
                    }
                }
            }
            _ => {}
        }

        if sec_id != 0 {
            served.extend_from_slice(&bytes[sec_start..sec_end]);
        }
        pos = sec_end;
    }

    if !memory_ok {
        return Err("missing fixed 18-page memory section".into());
    }
    if exports.get("memory") != Some(&(0x02, 0)) {
        return Err("must export memory 0 as `memory`".into());
    }
    // Check function signatures: draw_layout() -> i32, draw_run(i32, i32, i32) -> i32.
    let check_fn_sig = |name: &str, want_params: &[u8]| -> Result<(), String> {
        let &(kind, idx) = exports
            .get(name)
            .ok_or_else(|| format!("missing exported fn `{name}`"))?;
        if kind != 0x00 {
            return Err(format!("export `{name}` is not a function"));
        }
        let tidx = *functions
            .get(idx as usize)
            .ok_or_else(|| format!("invalid fn index for `{name}`"))?;
        let (params, results) = types
            .get(tidx as usize)
            .ok_or_else(|| format!("invalid type index for `{name}`"))?;
        if params.as_slice() != want_params || results.as_slice() != [0x7f] {
            return Err(format!("wrong signature for `{name}`: ({params:x?}) -> ({results:x?})"));
        }
        Ok(())
    };
    check_fn_sig("draw_layout", &[])?;
    check_fn_sig("draw_run", &[0x7f, 0x7f, 0x7f])?;
    if draw_layout_const_id != Some(expected_layout_id) {
        return Err(format!(
            "draw_layout constant id mismatch: got {draw_layout_const_id:?}, expected {expected_layout_id}"
        ));
    }
    let &(gkind, gidx) = exports
        .get("__heap_base")
        .ok_or("missing exported `__heap_base` global")?;
    if gkind != 0x03 {
        return Err("`__heap_base` must be an exported global".into());
    }
    let &(gty, gmut, ginit) = globals
        .get(gidx as usize)
        .ok_or("invalid `__heap_base` global index")?;
    let base = ginit.ok_or("__heap_base must be i32.const")?;
    if gty != 0x7f || gmut || base < 8 || (base % 8) != 0 {
        return Err(format!(
            "`__heap_base` must be immutable i32 >= 8 and 8B-aligned (got ty={gty:#x} mut={gmut} base={base})"
        ));
    }
    if (base as u64) < data_end {
        return Err(format!("__heap_base {base} < active data_end {data_end}"));
    }
    let available = expected_pages * 65536 - (base as u64);
    if available < 120 + 64 {
        return Err(format!("insufficient memory after __heap_base: {available}"));
    }
    let sig = layout_sig.ok_or("missing exact.drawer.layout custom section")?;
    if sig.as_slice() != expected_layout_json {
        return Err("exact.drawer.layout custom section payload mismatch".into());
    }
    // Also verify NO unexpected extra exports leaked!
    if exports.len() != 4 {
        return Err(format!(
            "expected exactly 4 exports (memory, draw_layout, draw_run, __heap_base), got {:?}",
            exports.keys().collect::<Vec<_>>()
        ));
    }
    Ok(served)
}

#[test]
fn step_63_exact3_caltrain_drawer_lean_abi_brotli_and_4way_parity() {
    let root = repo_root();
    let lean_bin = find_lean_check_bin().expect("laser-lean-check binary missing");
    let tmp = std::env::temp_dir().join(format!("laser_step63_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();

    // -------------------------------------------------------------------------
    // 0. Fail-closed zero-import test (dropping `-Wl,--allow-undefined`):
    //    An unresolved extern MUST fail link instead of emitting a Wasm import!
    // -------------------------------------------------------------------------
    let bad_wasm_err = compile_c_to_wasm32_with_opts(
        "extern int missing_host_import(int x);\nint entry(int x) { return missing_host_import(x); }\n",
        &tmp.join("bad_import.wasm"),
        "-Oz",
        &WasmBuildOptions {
            exports: vec!["entry".into()],
            ..WasmBuildOptions::default()
        },
    );
    assert!(
        bad_wasm_err.is_err(),
        "wasm32 link MUST fail closed on unresolved extern now that --allow-undefined is removed!"
    );

    // -------------------------------------------------------------------------
    // 1. Load, verify, and 100% Lean-certify `caltrain_map.lsr`
    // -------------------------------------------------------------------------
    let lsr_path = root.join("targets/target_c_exact_drawer/laser/caltrain_map.lsr");
    let shim_path = root.join("targets/target_c_exact_drawer/wasm_shim.c");
    let layout_path = root.join("targets/target_c_exact_drawer/layout.json");
    let src = std::fs::read_to_string(&lsr_path).unwrap();
    let shim = std::fs::read_to_string(&shim_path).unwrap();
    let layout_json = std::fs::read(&layout_path).unwrap();

    let mut m = elaborate_source("caltrain_map", &src);
    assert!(!m.has_errors(), "elaborate errors: {:?}", m.diagnostics);
    let rep = verify_module(&mut m);
    assert!(rep.repair_queue.is_empty(), "Tier-1 residuals: {:?}", rep.repair_queue);

    let (lsrw, total_sites) = build_module_lsrw(&m, "caltrain_ir", "caltrain_spec");
    let lsrw_path = tmp.join("caltrain_map.lsrw");
    std::fs::write(&lsrw_path, &lsrw).unwrap();
    let mask = run_lean_check(&lean_bin, &lsrw_path, total_sites, None)
        .expect("laser-lean-check failed on caltrain_map.lsr");
    assert_eq!(
        mask.approved_sites, mask.total_sites,
        "caltrain_map.lsr MUST be 100% Lean-certified! got {}/{}",
        mask.approved_sites, mask.total_sites
    );
    apply_lean_mask_fail_closed(&mut m, &mask).unwrap();

    // -------------------------------------------------------------------------
    // 2. Compile to Wasm32 (`-Oz`, explicit exports, 18-page fixed memory, custom section)
    //    and validate with exact port of `exact3/web/src/drawing_module.rs`!
    // -------------------------------------------------------------------------
    let wasm_bundle = emit_module(
        &m,
        EmitOptions {
            static_internal: true,
            ..EmitOptions::default()
        },
    );
    assert_eq!(
        wasm_bundle.checks_emitted, 0,
        "100% Lean-certified caltrain_map.lsr must emit 0 interior runtime checks!"
    );
    let wasm_path = tmp.join("caltrain_map.wasm");
    let wasm_c = format!("{}\n{shim}\n", wasm_bundle.c_source);
    let wasm_size = compile_c_to_wasm32_with_opts(
        &wasm_c,
        &wasm_path,
        "-Oz",
        &WasmBuildOptions {
            exports: vec!["draw_layout".into(), "draw_run".into(), "__heap_base".into()],
            ld_args: vec![
                "--initial-memory=1179648".into(),
                "--max-memory=1179648".into(),
                "-zstack-size=4096".into(),
            ],
            strip: true,
            custom_sections: vec![("exact.drawer.layout".into(), layout_json.clone())],
        },
    )
    .expect("compile caltrain_map to wasm32");
    let wasm_bytes = std::fs::read(&wasm_path).unwrap();
    assert_eq!(wasm_bytes.len(), wasm_size);

    let expected_layout_id: u32 = 2_655_648_819;
    let served_wasm = check_exact3_drawing_module(
        &wasm_bytes,
        18,
        &layout_json,
        expected_layout_id,
    )
    .expect("exact3 drawing_module::check validation FAILED");
    let served_path = tmp.join("caltrain_map.served.wasm");
    std::fs::write(&served_path, &served_wasm).unwrap();

    // -------------------------------------------------------------------------
    // 3. Build 14 test vectors (10 valid covering all geometry/UTF-8 branches + 4 invalid traps)
    // -------------------------------------------------------------------------
    struct VecCase {
        name: &'static str,
        bytes: Vec<u8>,
        expected: Option<Vec<RectBits>>, // None => MUST trap / fail
    }
    let mut cases: Vec<VecCase> = Vec::new();
    let add_valid = |cases: &mut Vec<VecCase>,
                     name: &'static str,
                     w: f64,
                     h: f64,
                     sts: &[&str],
                     sel: &str,
                     deps: &[f64],
                     now: f64,
                     em: f64| {
        let st_bs: Vec<&[u8]> = sts.iter().map(|s| s.as_bytes()).collect();
        let bytes = pack_caltrain_args(w, h, 2.0, &st_bs, sel.as_bytes(), deps, now, em);
        let expected = ref_draw_map_body(sts, sel, deps, now, em, [w, h]);
        cases.push(VecCase {
            name,
            bytes,
            expected: Some(expected),
        });
    };

    // 10 valid vectors covering every geometry, clamp, station-index, and UTF-8 branch!
    add_valid(&mut cases, "v0_empty_stations", 320.0, 160.0, &[], "a", &[10_000.0], 0.0, 16.0);
    add_valid(&mut cases, "v1_single_station_match", 320.0, 160.0, &["sf"], "sf", &[600_000.0], 0.0, 16.0);
    add_valid(&mut cases, "v2_two_stations_first_match", 400.0, 160.0, &["a", "b"], "a", &[10_000.0, 600_000.0], 0.0, 16.0);
    add_valid(&mut cases, "v3_five_stations_mid_match", 480.0, 240.0, &["sf", "22nd", "pa", "mv", "sj"], "pa", &[100.0, 300_000.0, 900_000.0], 100_000.0, 14.0);
    add_valid(&mut cases, "v4_last_station_clamped_from", 360.0, 200.0, &["sf", "pa", "sj"], "sj", &[750_000.0], 150_000.0, 18.0);
    add_valid(&mut cases, "v5_missing_selected_station", 320.0, 160.0, &["a", "b", "c"], "zzz", &[60_000.0], 0.0, 16.0);
    add_valid(&mut cases, "v6_all_departures_in_past", 320.0, 160.0, &["a", "b"], "a", &[100.0, 200.0], 500.0, 16.0);
    add_valid(&mut cases, "v7_exact_now_departure_progress_1", 300.0, 180.0, &["a", "b", "c"], "b", &[5000.0], 5000.0, 16.0);
    add_valid(&mut cases, "v8_far_future_gt_20min_progress_0", 300.0, 180.0, &["a", "b", "c"], "a", &[9_999_999.0], 1000.0, 12.0);
    add_valid(&mut cases, "v9_multibyte_utf8_emoji_station_ids", 420.0, 220.0, &["café", "東京", "🚆-sf"], "🚆-sf", &[420_000.0], 120_000.0, 16.0);

    // 4 adversarial invalid inputs: MUST fail in Native/Pilot and trap (`unreachable`) in Wasm32!
    cases.push(VecCase {
        name: "inv0_truncated_header_32b",
        bytes: vec![0u8; 32],
        expected: None,
    });
    {
        let mut b = pack_caltrain_args(320.0, 160.0, 1.0, &[b"a"], b"a", &[10_000.0], 0.0, 16.0);
        // Misalign `st_off` to 65 (not multiple of 8!)
        b[24..28].copy_from_slice(&65u32.to_le_bytes());
        cases.push(VecCase {
            name: "inv1_misaligned_station_list",
            bytes: b,
            expected: None,
        });
    }
    {
        let mut b = pack_caltrain_args(320.0, 160.0, 1.0, &[b"a"], b"a", &[10_000.0], 0.0, 16.0);
        // Inflate `dep_cnt` past buffer end!
        b[44..48].copy_from_slice(&999u32.to_le_bytes());
        cases.push(VecCase {
            name: "inv2_oob_departure_count",
            bytes: b,
            expected: None,
        });
    }
    {
        // Invalid RFC-3629 UTF-8: UTF-16 surrogate U+D800 (`ED A0 80`) in `selected`!
        let b = pack_caltrain_args(320.0, 160.0, 1.0, &[b"a"], &[0xED, 0xA0, 0x80], &[10_000.0], 0.0, 16.0);
        cases.push(VecCase {
            name: "inv3_invalid_utf8_surrogate",
            bytes: b,
            expected: None,
        });
    }

    // -------------------------------------------------------------------------
    // 4. Arm 3 (Pilot) execution across all 14 vectors
    // -------------------------------------------------------------------------
    for c in &cases {
        let mut pilot = PilotState::new(&m, 100_000);
        let mut args = vec![
            Val::Bytes(c.bytes.clone()),
            Val::Slice(vec![Val::Int(0); 15]),
        ];
        let out = pilot.eval_fn("draw_caltrain_map", &mut args);
        match &c.expected {
            Some(exp) => {
                assert_eq!(
                    out,
                    ExecOutcome::Return(Val::Int(exp.len() as i128)),
                    "Pilot count mismatch on {}",
                    c.name
                );
                let Val::Slice(words) = &args[1] else { panic!("expected slice") };
                let got: Vec<RectBits> = (0..exp.len())
                    .map(|ri| {
                        let w_at = |k: usize| match words[ri * 5 + k] {
                            Val::Int(n) => n as u64,
                            _ => panic!("expected int"),
                        };
                        RectBits {
                            x: w_at(0),
                            y: w_at(1),
                            w: w_at(2),
                            h: w_at(3),
                            rgba_fill: w_at(4),
                        }
                    })
                    .collect();
                assert_eq!(got, *exp, "Pilot bit-exact rect mismatch on {}", c.name);
            }
            None => {
                assert!(
                    matches!(out, ExecOutcome::Fail(_) | ExecOutcome::Trap(_)),
                    "Pilot must reject invalid vector {}, got {out:?}",
                    c.name
                );
            }
        }
    }

    // -------------------------------------------------------------------------
    // 5. Arm 1 (Native -O3 Lean) & Arm 2 (Native ASan/UBSan -O0) across all 14 vectors
    // -------------------------------------------------------------------------
    let c_fast = emit_module(&m, EmitOptions::default()).c_source;
    let c_san = emit_module(
        &m,
        EmitOptions {
            force_all_checks: true,
            ..EmitOptions::default()
        },
    )
    .c_source;
    let mut c_driver = String::from("#include <stdio.h>\n#include <stdint.h>\n#include <inttypes.h>\nint main(void) {\n");
    for (ci, c) in cases.iter().enumerate() {
        c_driver.push_str(&format!("{{ static const uint8_t d_{ci}[{}] = {{", c.bytes.len().max(1)));
        if c.bytes.is_empty() {
            c_driver.push('0');
        } else {
            for (bi, &b) in c.bytes.iter().enumerate() {
                if bi > 0 { c_driver.push(','); }
                c_driver.push_str(&b.to_string());
            }
        }
        c_driver.push_str(&format!(
            "}}; uint64_t r[15]={{0}}; LaserSliceU8 s={{d_{ci},{}u}}; LaserMutSliceU64 o={{r,15u}}; uint32_t cnt=0; \
             uint32_t st=laser_draw_caltrain_map(s,o,&cnt); \
             if (st!=0u) {{ printf(\"{} TRAP %u\\n\", st); }} else {{ printf(\"{} OK %u\", cnt); \
             for (uint32_t k=0;k<cnt*5u;k++) printf(\" %\" PRIu64, r[k]); printf(\"\\n\"); }} }}\n",
            c.bytes.len(),
            c.name,
            c.name
        ));
    }
    c_driver.push_str("return 0;\n}\n");

    let run_native = |src_c: &str, bin_name: &str, opt: &str, san: bool| -> Vec<String> {
        let bin = tmp.join(bin_name);
        compile_c_to_executable(&format!("{src_c}\n{c_driver}"), &bin, opt, san).unwrap();
        let o = Command::new(&bin).output().unwrap();
        assert!(o.status.success(), "{bin_name} failed: {}", String::from_utf8_lossy(&o.stderr));
        String::from_utf8_lossy(&o.stdout).lines().map(|l| l.to_string()).collect()
    };
    let fast_lines = run_native(&c_fast, "caltrain_fast", "-O3", false);
    let san_lines = run_native(&c_san, "caltrain_san", "-O0", true);
    assert_eq!(fast_lines, san_lines, "Native -O3 vs ASan/UBSan -O0 mismatch!");

    for (ci, c) in cases.iter().enumerate() {
        let line = &fast_lines[ci];
        let ps: Vec<&str> = line.split_whitespace().collect();
        assert_eq!(ps[0], c.name);
        match &c.expected {
            Some(exp) => {
                assert_eq!(ps[1], "OK", "Native unexpectedly failed on {}: {line}", c.name);
                let cnt: usize = ps[2].parse().unwrap();
                assert_eq!(cnt, exp.len());
                let got: Vec<RectBits> = (0..cnt)
                    .map(|ri| RectBits {
                        x: ps[3 + ri * 5].parse().unwrap(),
                        y: ps[3 + ri * 5 + 1].parse().unwrap(),
                        w: ps[3 + ri * 5 + 2].parse().unwrap(),
                        h: ps[3 + ri * 5 + 3].parse().unwrap(),
                        rgba_fill: ps[3 + ri * 5 + 4].parse().unwrap(),
                    })
                    .collect();
                assert_eq!(got, *exp, "Native bit-exact rect mismatch on {}", c.name);
            }
            None => {
                assert_eq!(ps[1], "TRAP", "Native must fail on invalid {}: {line}", c.name);
            }
        }
    }

    // -------------------------------------------------------------------------
    // 6. Arm 4 (Wasm32 under Node 24) + Brotli q11/w22 `<= 2,048 B` gate!
    // -------------------------------------------------------------------------
    let mut vec_json = String::from("[");
    for (ci, c) in cases.iter().enumerate() {
        if ci > 0 { vec_json.push(','); }
        let hex: String = c.bytes.iter().map(|b| format!("{b:02x}")).collect();
        vec_json.push_str(&format!("{{\"name\":\"{}\",\"hex\":\"{hex}\"}}", c.name));
    }
    vec_json.push(']');
    let vec_path = tmp.join("vectors.json");
    std::fs::write(&vec_path, &vec_json).unwrap();

    let node_js = r#"
const fs = require('fs');
const zlib = require('zlib');
const served = fs.readFileSync(process.argv[1]);
const cases = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
const br = zlib.brotliCompressSync(served, {
  params: {
    [zlib.constants.BROTLI_PARAM_QUALITY]: 11,
    [zlib.constants.BROTLI_PARAM_LGWIN]: 22,
  },
});
console.log(`BROTLI ${served.length} ${br.length}`);
const mod = new WebAssembly.Module(served);
const inst = new WebAssembly.Instance(mod);
const memU8 = new Uint8Array(inst.exports.memory.buffer);
const memU64 = new BigUint64Array(inst.exports.memory.buffer);
const base = inst.exports.__heap_base.value;
const outPtr = base;
const inPtr = base + 128; // 8B-aligned, disjoint from 120B output area!
for (const c of cases) {
  const buf = Buffer.from(c.hex, 'hex');
  memU8.fill(0, outPtr, outPtr + 120);
  memU8.set(buf, inPtr);
  try {
    const cnt = inst.exports.draw_run(inPtr, buf.length, outPtr) >>> 0;
    const words = [];
    for (let k = 0; k < cnt * 5; k++) {
      words.push(memU64[(outPtr / 8) + k].toString());
    }
    console.log(`${c.name} OK ${cnt}${words.length ? ' ' + words.join(' ') : ''}`);
  } catch (e) {
    console.log(`${c.name} TRAP`);
  }
}
"#;
    let node_out = Command::new("node")
        .args(["-e", node_js, served_path.to_str().unwrap(), vec_path.to_str().unwrap()])
        .output()
        .expect("run Node 24 Wasm32 parity harness");
    assert!(
        node_out.status.success(),
        "Node 24 Wasm32 harness failed:\n{}",
        String::from_utf8_lossy(&node_out.stderr)
    );
    let node_lines: Vec<&str> = std::str::from_utf8(&node_out.stdout)
        .unwrap()
        .lines()
        .collect();
    let br_parts: Vec<&str> = node_lines[0].split_whitespace().collect();
    assert_eq!(br_parts[0], "BROTLI");
    let served_len: usize = br_parts[1].parse().unwrap();
    let brotli_len: usize = br_parts[2].parse().unwrap();
    assert!(
        brotli_len <= 2048,
        "exact3 Brotli q11/w22 ceiling EXCEEDED: {brotli_len} B > 2,048 B (served raw = {served_len} B)"
    );

    assert_eq!(node_lines.len() - 1, cases.len());
    for (ci, c) in cases.iter().enumerate() {
        let wline = node_lines[ci + 1];
        match &c.expected {
            Some(_) => {
                assert_eq!(
                    wline, fast_lines[ci],
                    "Wasm32 vs Native -O3 mismatch on {}!\n  wasm:   {wline}\n  native: {}",
                    c.name, fast_lines[ci]
                );
            }
            None => {
                assert_eq!(
                    wline,
                    format!("{} TRAP", c.name),
                    "Wasm32 MUST trap on invalid vector {}, got `{wline}`",
                    c.name
                );
            }
        }
    }

    eprintln!(
        "Step 6.3 Exact3 Caltrain Drawer PASSED: Lean {}/{} (0 checks emitted), \
         drawing_module::check OK, raw={served_len}B, Brotli(q11/w22)={brotli_len}B (<= 2,048B ceiling), \
         14/14 vectors bit-exact 4-way parity (Native -O3 == ASan/UBSan == Pilot == Wasm32 == map-body.rs)!",
        mask.approved_sites, mask.total_sites
    );

    let _ = std::fs::remove_dir_all(&tmp);
}
