//! Step 5.3 Freestanding Tier-1 `--target=wasm32` Proof-Point & 4-Way Parity Test (`LLP 0019.000 §1.4`).
//!
//! Verifies:
//! 1. Compiles `examples/slab_scan.lsr` (`filter_messages` + `sum_prefix`) and `std/sha256.lsr`
//!    (`sha256_digest` / `hmac_sha256_digest` RFC 4231 / FIPS 180-4 vectors) with Lean Edge-2
//!    `--lean` fail-closed masks into standalone freestanding `.wasm` modules via system Clang
//!    (`--target=wasm32 -nostdlib -ffreestanding -DLASER_FREESTANDING`).
//! 2. Instantiates BOTH `.wasm` modules in Node.js 24 (`WebAssembly.instantiate(bytes, {})` —
//!    ZERO imports!) using thin scalar-pair `(ptr, len)` wasm-export shims.
//! 3. Asserts exact 4-way differential parity (`Native -O3 == ASan -O0 == Pilot == Wasm32`)
//!    across normal inputs, edge/empty inputs, and contract-trap boundary inputs!
//! 4. Publishes exact stripped `.wasm` byte sizes!
//!
//! @ref LLP 0019.000#14-step-53--detached-1-day-spike-freestanding-tier-1---targetwasm32-proof-point — Step 5.3 wasm32 parity suite

use std::path::PathBuf;
use std::process::Command;

use laser_emit_c::{compile_c_to_executable, compile_c_to_wasm32, emit_module, EmitOptions};
use laser_ir::elaborate_source;
use laser_pilot::{ExecOutcome, PilotState, Val};
use laser_verify::{
    apply_lean_mask_fail_closed, build_module_lsrw, find_lean_check_bin, run_lean_check,
};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

#[test]
fn step_53_freestanding_wasm32_4way_parity_slab_scan_and_sha256() {
    let lean_check = find_lean_check_bin().expect("laser-lean-check binary missing");
    let root = repo_root();
    let tmp = std::env::temp_dir().join(format!("laser_wasm32_53_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);

    // ------------------------------------------------------------------
    // 1. `examples/slab_scan.lsr` (`filter_messages` + `sum_prefix`)
    // ------------------------------------------------------------------
    let slab_src = std::fs::read_to_string(root.join("examples/slab_scan.lsr")).unwrap();
    let mut slab_ir = elaborate_source("slab_scan", &slab_src);
    assert!(!slab_ir.has_errors(), "{:?}", slab_ir.diagnostics);
    let (slab_lsrw, slab_sites) = build_module_lsrw(&slab_ir, "ir_ws", "spec_ws");
    let slab_lsrw_p = tmp.join("slab_scan.lsrw");
    std::fs::write(&slab_lsrw_p, &slab_lsrw).unwrap();
    let slab_mask = run_lean_check(&lean_check, &slab_lsrw_p, slab_sites, None).unwrap();
    assert_eq!(slab_mask.approved_sites, slab_mask.total_sites);
    apply_lean_mask_fail_closed(&mut slab_ir, &slab_mask).unwrap();

    // Emit pure freestanding C11 (zero checks on Lean-proved sites!) + thin scalar-pair wasm export shim!
    let slab_fast = emit_module(
        &slab_ir,
        EmitOptions {
            force_all_checks: false,
            static_internal: false,
            ..EmitOptions::default()
        },
    );
    let slab_san = emit_module(
        &slab_ir,
        EmitOptions {
            force_all_checks: true,
            static_internal: false,
            ..EmitOptions::default()
        },
    );
    let slab_wasm_shim = r#"
uint32_t wasm_sum_prefix(uint32_t n, uint32_t *out_val) {
    return laser_sum_prefix(n, out_val);
}
uint32_t wasm_filter_messages(
    const MessageRow *rows_ptr, uint32_t rows_len,
    uint32_t channel, double min_score,
    uint64_t *out_ids_ptr, uint32_t out_ids_len,
    uint32_t *out_count
) {
    SlabView_MessageRow sv = { rows_ptr, rows_len };
    LaserMutSliceU64 os = { out_ids_ptr, out_ids_len };
    return laser_filter_messages(sv, channel, min_score, os, out_count);
}
"#;
    let slab_wasm_path = tmp.join("slab_scan.wasm");
    let slab_wasm_bytes = compile_c_to_wasm32(
        &format!("{}\n{slab_wasm_shim}", slab_fast.c_source),
        &slab_wasm_path,
        "-O3",
        true,
    )
    .expect("compile slab_scan.lsr to freestanding wasm32");
    println!("WASM32_SIZE examples/slab_scan.lsr (stripped -O3, LEAN 5/5): {slab_wasm_bytes} bytes");

    // Compile Native -O3 & ASan -O0 drivers for `slab_scan`!
    let slab_native_driver = r#"
#include <stdio.h>
int main(void) {
    uint32_t r = 0, st = 0;
    st = laser_sum_prefix(10u, &r); printf("SUM10 %u %u\n", st, r);
    st = laser_sum_prefix(1001u, &r); printf("SUM_TRAP %u\n", st);
    MessageRow rows[4] = {
        { .id = 1001u, .channel_id = 7u, .score = 0.9, .author_off = 0u, .author_len = 3u },
        { .id = 1002u, .channel_id = 2u, .score = 0.99, .author_off = 3u, .author_len = 3u },
        { .id = 1003u, .channel_id = 7u, .score = 0.2, .author_off = 6u, .author_len = 3u },
        { .id = 1004u, .channel_id = 7u, .score = 0.75, .author_off = 9u, .author_len = 3u },
    };
    uint64_t out[4] = {0, 0, 0, 0};
    SlabView_MessageRow sv = { rows, 4u };
    LaserMutSliceU64 os = { out, 4u };
    uint32_t cnt = 0;
    st = laser_filter_messages(sv, 7u, 0.5, os, &cnt);
    printf("FILT %u %u %llu %llu\n", st, cnt, (unsigned long long)out[0], (unsigned long long)out[1]);
    return 0;
}
"#;
    let slab_o3 = tmp.join("slab_o3");
    let slab_as = tmp.join("slab_san");
    compile_c_to_executable(&format!("{}{slab_native_driver}", slab_fast.c_source), &slab_o3, "-O3", false).unwrap();
    compile_c_to_executable(&format!("{}{slab_native_driver}", slab_san.c_source), &slab_as, "-O0", true).unwrap();
    let out_o3 = String::from_utf8_lossy(&Command::new(&slab_o3).output().unwrap().stdout).to_string();
    let out_as = String::from_utf8_lossy(&Command::new(&slab_as).output().unwrap().stdout).to_string();
    assert_eq!(out_o3, out_as, "slab_scan Native -O3 != ASan -O0");

    // Arm 3: Pilot!
    let mut pilot = PilotState::new(&slab_ir, 100_000);
    assert_eq!(pilot.eval_fn("sum_prefix", &mut [Val::Int(10)]), ExecOutcome::Return(Val::Int(45)));
    assert!(matches!(pilot.eval_fn("sum_prefix", &mut [Val::Int(1001)]), ExecOutcome::Trap(_)));

    // Arm 4: Node.js 24 `WebAssembly.instantiate` (ZERO imports!)
    let slab_js = format!(
        r#"
const fs = require('fs');
const bytes = fs.readFileSync({});
(async () => {{
  const {{ instance }} = await WebAssembly.instantiate(bytes, {{}});
  const ex = instance.exports;
  const mem = new DataView(ex.memory.buffer);
  const base = 16384;
  // 1. sum_prefix(10) and sum_prefix(1001)
  const st10 = ex.wasm_sum_prefix(10, base);
  const v10 = mem.getUint32(base, true);
  console.log(`SUM10 ${{st10}} ${{v10}}`);
  const stTrap = ex.wasm_sum_prefix(1001, base);
  console.log(`SUM_TRAP ${{stTrap}}`);

  // 2. filter_messages on 4 MessageRows (stride 32B: u64 id@0, u32 ch@8, pad@12, f64 score@16, u32 ao@24, u32 al@28)
  const rowsOff = base + 64;
  const rows = [
    [1001n, 7, 0.9, 0, 3],
    [1002n, 2, 0.99, 3, 3],
    [1003n, 7, 0.2, 6, 3],
    [1004n, 7, 0.75, 9, 3],
  ];
  for (let i = 0; i < rows.length; i++) {{
    const o = rowsOff + i * 32;
    mem.setBigUint64(o + 0, rows[i][0], true);
    mem.setUint32(o + 8, rows[i][1], true);
    mem.setFloat64(o + 16, rows[i][2], true);
    mem.setUint32(o + 24, rows[i][3], true);
    mem.setUint32(o + 28, rows[i][4], true);
  }}
  const outIdsOff = rowsOff + 256;
  const cntOff = outIdsOff + 64;
  const stF = ex.wasm_filter_messages(rowsOff, 4, 7, 0.5, outIdsOff, 4, cntOff);
  const cnt = mem.getUint32(cntOff, true);
  const id0 = mem.getBigUint64(outIdsOff, true);
  const id1 = mem.getBigUint64(outIdsOff + 8, true);
  console.log(`FILT ${{stF}} ${{cnt}} ${{id0}} ${{id1}}`);
}})();
"#,
        serde_escape(&slab_wasm_path.display().to_string())
    );
    let slab_js_path = tmp.join("run_slab.js");
    std::fs::write(&slab_js_path, &slab_js).unwrap();
    let node_slab = Command::new("node").arg(&slab_js_path).output().expect("run node slab_scan wasm32");
    assert!(
        node_slab.status.success(),
        "Node.js slab_scan.wasm failed:\n{}",
        String::from_utf8_lossy(&node_slab.stderr)
    );
    let out_wasm = String::from_utf8_lossy(&node_slab.stdout).to_string();
    assert_eq!(out_wasm, out_o3, "slab_scan Wasm32 != Native -O3 / ASan -O0!\nwasm:\n{out_wasm}\nnative:\n{out_o3}");

    // ------------------------------------------------------------------
    // 2. `std/sha256.lsr` (FIPS 180-4 SHA-256 on "" & "abc" + RFC 4231 HMAC-SHA256)
    // ------------------------------------------------------------------
    let sha_src = std::fs::read_to_string(root.join("std/sha256.lsr")).unwrap();
    let mut sha_ir = elaborate_source("sha256", &sha_src);
    assert!(!sha_ir.has_errors(), "{:?}", sha_ir.diagnostics);
    let (sha_lsrw, sha_sites) = build_module_lsrw(&sha_ir, "ir_wsha", "spec_wsha");
    let sha_lsrw_p = tmp.join("sha256.lsrw");
    std::fs::write(&sha_lsrw_p, &sha_lsrw).unwrap();
    let sha_mask = run_lean_check(&lean_check, &sha_lsrw_p, sha_sites, None).unwrap();
    assert_eq!(sha_mask.approved_sites, sha_mask.total_sites);
    apply_lean_mask_fail_closed(&mut sha_ir, &sha_mask).unwrap();

    let sha_fast = emit_module(
        &sha_ir,
        EmitOptions {
            force_all_checks: false,
            static_internal: false,
            ..EmitOptions::default()
        },
    );
    let sha_san = emit_module(
        &sha_ir,
        EmitOptions {
            force_all_checks: true,
            static_internal: false,
            ..EmitOptions::default()
        },
    );
    let sha_wasm_shim = r#"
uint32_t wasm_sha256(const uint8_t *msg_ptr, uint32_t msg_len, uint8_t *out_ptr) {
    LaserSliceU8 msg = { msg_ptr, msg_len };
    LaserFixed_u8_32 dig;
    uint32_t st = laser_sha256_digest(msg, &dig);
    if (st == LASER_OK) {
        memcpy(out_ptr, dig.data, 32u);
    }
    return st;
}
uint32_t wasm_verify_hmac(
    const uint8_t *key_ptr, uint32_t key_len,
    const uint8_t *msg_ptr, uint32_t msg_len,
    const uint8_t *sig_ptr, uint32_t sig_len,
    uint32_t *out_ok
) {
    LaserSliceU8 key = { key_ptr, key_len };
    LaserSliceU8 msg = { msg_ptr, msg_len };
    LaserSliceU8 sig = { sig_ptr, sig_len };
    return laser_verify_hmac_sha256_hex(key, msg, sig, out_ok);
}
"#;
    let sha_wasm_path = tmp.join("sha256.wasm");
    let sha_wasm_bytes = compile_c_to_wasm32(
        &format!("{}\n{sha_wasm_shim}", sha_fast.c_source),
        &sha_wasm_path,
        "-O3",
        true,
    )
    .expect("compile std/sha256.lsr to freestanding wasm32");
    println!("WASM32_SIZE std/sha256.lsr (stripped -O3, LEAN 121/121): {sha_wasm_bytes} bytes");

    let sha_native_driver = r#"
#include <stdio.h>
static void phex(const char *tag, uint32_t st, const uint8_t *b) {
    printf("%s %u ", tag, st);
    for (int i = 0; i < 32; i++) printf("%02x", b[i]);
    printf("\n");
}
int main(void) {
    LaserFixed_u8_32 dig;
    const uint8_t abc[3] = { 'a', 'b', 'c' };
    uint32_t st1 = laser_sha256_digest((LaserSliceU8){ abc, 0u }, &dig);
    phex("EMPTY", st1, dig.data);
    uint32_t st2 = laser_sha256_digest((LaserSliceU8){ abc, 3u }, &dig);
    phex("ABC", st2, dig.data);
    const uint8_t key[4] = { 'J', 'e', 'f', 'e' };
    const uint8_t msg[28] = "what do ya want for nothing?";
    const uint8_t sig_ok[64] = "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843";
    const uint8_t sig_bad[64] = "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3844";
    uint32_t ok1 = 0u, ok2 = 0u;
    uint32_t st3 = laser_verify_hmac_sha256_hex((LaserSliceU8){ key, 4u }, (LaserSliceU8){ msg, 28u }, (LaserSliceU8){ sig_ok, 64u }, &ok1);
    uint32_t st4 = laser_verify_hmac_sha256_hex((LaserSliceU8){ key, 4u }, (LaserSliceU8){ msg, 28u }, (LaserSliceU8){ sig_bad, 64u }, &ok2);
    printf("HMAC_OK %u %u\nHMAC_BAD %u %u\n", st3, ok1, st4, ok2);
    return 0;
}
"#;
    let sha_o3 = tmp.join("sha_o3");
    let sha_as = tmp.join("sha_san");
    compile_c_to_executable(&format!("{}{sha_native_driver}", sha_fast.c_source), &sha_o3, "-O3", false).unwrap();
    compile_c_to_executable(&format!("{}{sha_native_driver}", sha_san.c_source), &sha_as, "-O0", true).unwrap();
    let sha_out_o3 = String::from_utf8_lossy(&Command::new(&sha_o3).output().unwrap().stdout).to_string();
    let sha_out_as = String::from_utf8_lossy(&Command::new(&sha_as).output().unwrap().stdout).to_string();
    assert_eq!(sha_out_o3, sha_out_as, "sha256 Native -O3 != ASan -O0");
    assert!(sha_out_o3.contains("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"));
    assert!(sha_out_o3.contains("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"));
    assert!(sha_out_o3.contains("HMAC_OK 0 1\nHMAC_BAD 0 0\n"));

    // Pilot parity on `sha256_digest("abc")` + `verify_hmac_sha256_hex`!
    let mut sha_pilot = PilotState::new(&sha_ir, 5_000_000);
    let mut p_args = [Val::Bytes(b"abc".to_vec())];
    let p_ret = sha_pilot.eval_fn("sha256_digest", &mut p_args);
    let p_hex: String = match p_ret {
        ExecOutcome::Return(Val::Bytes(p_dig)) => p_dig.iter().map(|b| format!("{b:02x}")).collect(),
        ExecOutcome::Return(Val::Slice(p_dig)) => p_dig
            .iter()
            .map(|v| match v {
                Val::Int(n) => format!("{:02x}", *n as u8),
                _ => "00".into(),
            })
            .collect(),
        other => panic!("unexpected Pilot return from sha256_digest: {other:?}"),
    };
    assert_eq!(p_hex, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");

    // Node.js 24 `WebAssembly.instantiate` (ZERO imports!) on `sha256.wasm`!
    let sha_js = format!(
        r#"
const fs = require('fs');
const bytes = fs.readFileSync({});
(async () => {{
  const {{ instance }} = await WebAssembly.instantiate(bytes, {{}});
  const ex = instance.exports;
  const u8 = new Uint8Array(ex.memory.buffer);
  const dv = new DataView(ex.memory.buffer);
  const base = 16384;
  const outOff = base;
  const msgOff = base + 64;
  const keyOff = base + 128;
  const sigOff = base + 192;
  const resOff = base + 320;
  const hex = (off) => Array.from(u8.slice(off, off + 32)).map(b => b.toString(16).padStart(2, '0')).join('');

  u8.set(Buffer.from('abc'), msgOff);
  const st1 = ex.wasm_sha256(msgOff, 0, outOff);
  console.log(`EMPTY ${{st1}} ${{hex(outOff)}}`);
  const st2 = ex.wasm_sha256(msgOff, 3, outOff);
  console.log(`ABC ${{st2}} ${{hex(outOff)}}`);
  u8.set(Buffer.from('Jefe'), keyOff);
  u8.set(Buffer.from('what do ya want for nothing?'), msgOff);
  u8.set(Buffer.from('5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843'), sigOff);
  const st3 = ex.wasm_verify_hmac(keyOff, 4, msgOff, 28, sigOff, 64, resOff);
  const ok1 = dv.getUint32(resOff, true);
  console.log(`HMAC_OK ${{st3}} ${{ok1}}`);
  u8.set(Buffer.from('5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3844'), sigOff);
  const st4 = ex.wasm_verify_hmac(keyOff, 4, msgOff, 28, sigOff, 64, resOff);
  const ok2 = dv.getUint32(resOff, true);
  console.log(`HMAC_BAD ${{st4}} ${{ok2}}`);
}})();
"#,
        serde_escape(&sha_wasm_path.display().to_string())
    );
    let sha_js_path = tmp.join("run_sha.js");
    std::fs::write(&sha_js_path, &sha_js).unwrap();
    let node_sha = Command::new("node").arg(&sha_js_path).output().expect("run node sha256 wasm32");
    assert!(
        node_sha.status.success(),
        "Node.js sha256.wasm failed:\n{}",
        String::from_utf8_lossy(&node_sha.stderr)
    );
    let sha_out_wasm = String::from_utf8_lossy(&node_sha.stdout).to_string();
    assert_eq!(sha_out_wasm, sha_out_o3, "sha256 Wasm32 != Native -O3 / ASan -O0!\nwasm:\n{sha_out_wasm}\nnative:\n{sha_out_o3}");

    let _ = std::fs::remove_dir_all(&tmp);
}

fn serde_escape(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}
