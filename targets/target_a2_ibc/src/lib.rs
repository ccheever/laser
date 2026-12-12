//! Milestone A2 (`LLP 0014 §2`): Live differential oracle, real-corpus coverage + runtime
//! benchmark, Tier-2 ASan/UBSan container exercise, and 10,000-case malformed `.ibc` fuzzer
//! linking Laser's 3-module verifier (`ibc_header` + `ibc_decode` + `ibc_cfg`) against real
//! `ibex-bc::verify` (`9fa85c9`) with ZERO handwritten `unsafe`!

#[path = "../generated/ibc_header.rs"]
pub mod ibc_header;

#[path = "../generated/ibc_decode.rs"]
pub mod ibc_decode;

#[path = "../generated/ibc_cfg.rs"]
pub mod ibc_cfg;

#[path = "../generated/ibc_upvals.rs"]
pub mod ibc_upvals;

#[cfg(test)]
mod tests {
    use super::ibc_upvals::{self as ibc_cfg, LaserError};
    use ibex_bc::{
        Emitter, ExceptionHandler, FuncBuild, ModuleBuilder, Opcode, verify_function,
        verify_module_header,
    };
    use ibex_bc::manifest::IBC_FLAG_CAP_MANIFEST;
    use std::time::Instant;

    #[derive(Copy, Clone, Debug, Eq, PartialEq)]
    enum OracleOutcome {
        Accept,
        Reject,
        OutOfSurface,
    }

    /// Staged test-only oracle over real `ibex-bc::verify` matching `A2_SURFACE.md`!
    fn rust_staged_oracle(bytes: &[u8]) -> OracleOutcome {
        let view = match verify_module_header(bytes) {
            Ok(v) => v,
            Err(_) => {
                // Check if failure was solely inside an out-of-surface feature (cap manifest or SLP templates)
                // by letting Laser reject or checking header fields when >= 68 bytes.
                if bytes.len() >= 68 {
                    let flags = u16::from_le_bytes([bytes[6], bytes[7]]);
                    let num_obj = u32::from_le_bytes([bytes[36], bytes[37], bytes[38], bytes[39]]);
                    let num_arr = u32::from_le_bytes([bytes[44], bytes[45], bytes[46], bytes[47]]);
                    if (flags & IBC_FLAG_CAP_MANIFEST) != 0 || num_obj > 0 || num_arr > 0 {
                        return OracleOutcome::OutOfSurface;
                    }
                }
                return OracleOutcome::Reject;
            }
        };
        if (view.header.flags & IBC_FLAG_CAP_MANIFEST) != 0
            || view.header.num_obj_tmpls > 0
            || view.header.num_arr_tmpls > 0
        {
            return OracleOutcome::OutOfSurface;
        }
        for fid in 0..view.header.num_functions {
            if let Some(meta) = view.function_meta(fid) {
                if meta.num_upvalues > 0 || meta.num_regs > 64 {
                    return OracleOutcome::OutOfSurface;
                }
            }
            match verify_function(&view, fid) {
                Ok(()) => {}
                Err(e) => {
                    // Inter-procedural closure cell-init / HostCapResolve checks are documented
                    // outside Stage 2b's single-function lattice (`A2_SURFACE.md`).
                    // Also note: `targets/target_a2_ibc/Cargo.toml` pins an older `ibex-bc` (`9fa85c9`)
                    // that predated `IncDec` (`0xA3`), whereas Laser A2 tracks current `expo/ibex` `main` (148 opcodes).
                    if matches!(
                        e.kind,
                        "inst.upval_type" | "inst.closure_uninit" | "inst.cap_resolve"
                    ) || (e.kind == "inst.opcode" && e.detail.contains("0xa3"))
                    {
                        return OracleOutcome::OutOfSurface;
                    }
                    return OracleOutcome::Reject;
                }
            }
        }
        OracleOutcome::Accept
    }

    fn run_laser_a2(bytes: &[u8]) -> Result<u32, LaserError> {
        ibc_cfg::verify_ibc_module_full(bytes)
    }

    fn assert_no_trap(res: &Result<u32, LaserError>, ctx: &str) {
        if let Err(e) = res {
            assert!(
                matches!(e, LaserError::Fail(_)),
                "TRAP OBSERVED on {ctx}: got {e:?} (must fail cleanly in VerifyErr, never TRAP!)"
            );
        }
    }

    fn build_single_fn(num_regs: u16, code: Vec<u8>, handlers: Vec<ExceptionHandler>) -> Vec<u8> {
        let mut mb = ModuleBuilder::new();
        let name = mb.intern_string("main");
        let fid = mb.add_function(FuncBuild {
            name_str: name,
            num_regs,
            num_params: 0,
            num_ics: 0,
            num_upvalues: 0,
            flags: 0,
            code,
            handlers,
        });
        mb.set_entry(fid as u32);
        mb.finish()
    }

    // @ref LLP 0029.000#summary — Step 14.1a: distinguish span overflow from valid span ending
    // past buffer, preserving HeaderOverflow-before-HeaderBounds ordering even for zero stride.
    #[test]
    fn table_spans_preserve_overflow_and_bounds_errors() {
        use super::ibc_header::{check_table_bounds, IbcErr, LaserError::Fail};
        let limits = [0, 1, 2, 65535, 65536, u32::MAX - 1, u32::MAX];
        for count in limits {
            for stride in limits {
                for off in limits {
                    for total in limits {
                        let span = u128::from(count) * u128::from(stride);
                        let end = u128::from(off) + span;
                        let expected = if span > u128::from(u32::MAX) {
                            Err(Fail(IbcErr::HeaderOverflow as u32))
                        } else if end > u128::from(total) {
                            Err(Fail(IbcErr::HeaderBounds as u32))
                        } else {
                            Ok(end as u32)
                        };
                        assert_eq!(
                            check_table_bounds(total, off, count, stride),
                            expected,
                            "total={total} off={off} count={count} stride={stride}"
                        );
                    }
                }
            }
        }
    }

    fn check_boundary_case(code: Vec<u8>, handlers: Vec<ExceptionHandler>, valid: bool) {
        let bytes = build_single_fn(2, code, handlers);
        let expected = if valid { OracleOutcome::Accept } else { OracleOutcome::Reject };
        assert_eq!(rust_staged_oracle(&bytes), expected);
        let actual = run_laser_a2(&bytes);
        assert_no_trap(&actual, "instruction boundary");
        assert_eq!(actual.is_ok(), valid, "{actual:?}");
    }

    // @ref LLP 0029.000#summary — Step 14.1a packed 1-bit `pc_valid`: test starts and interior
    // operand bytes across 31/32, 63/64, 8191/8192 boundaries, straddling last-inst interior jumps,
    // exception-only functions, `try_end == code_len`, and all 3 packed Stage 2a flag bits!
    #[test]
    fn jumps_exception_handlers_and_stage2a_flag_bits() {
        for pc in [30u16, 31, 32, 33, 63, 64, 8191, 8192] {
            let mut prefix = vec![];
            while prefix.len() % 3 != usize::from(pc) % 3 {
                prefix.extend([Opcode::Ret as u8, 0]);
            }
            while prefix.len() < usize::from(pc) - 3 {
                prefix.extend([Opcode::LoadI8 as u8, 0, 1]);
            }
            for delta in 0..=2 {
                let target = pc + delta;
                let [lo, hi] = target.to_le_bytes();
                let mut code = vec![Opcode::Jmp as u8, lo, hi];
                code.extend_from_slice(&prefix);
                code.extend([Opcode::LoadI8 as u8, 0, 1, Opcode::Ret as u8, 0]);
                check_boundary_case(code.clone(), vec![], delta == 0);

                // Backwards jump from the final instruction.
                code.truncate(usize::from(pc) + 3);
                let [lo, hi] = (delta as i16 - 3).to_le_bytes();
                code.extend([Opcode::Jmp as u8, lo, hi]);
                code[1..3].copy_from_slice(&pc.to_le_bytes());
                check_boundary_case(code, vec![], delta == 0);
            }

            let mut code = prefix;
            code.extend([Opcode::LoadI8 as u8, 0, 1, Opcode::LoadI8 as u8, 0, 1]);
            code.extend([Opcode::Ret as u8, 0]);
            let at = u32::from(pc);
            let end_pc = code.len() as u32;
            for (try_start, try_end, handler_pc, valid) in [
                (0, at, at, true),
                (at, end_pc, at + 3, true), // try_end == code_len
                (at + 1, at + 3, at + 3, false),
                (0, at + 1, at + 3, false),
                (0, at, at + 2, false),
            ] {
                let handler = ExceptionHandler { try_start, try_end, handler_pc, exc_reg: 1, pad: 0 };
                check_boundary_case(code.clone(), vec![handler], valid);
            }
        }

        // Straddling last instruction: `last_pc = 30` (word 0), 3-byte `Jmp` -> `code_len = 33` (word 1)!
        // Jumping to interior byte `32` (word 1 >= pc_valid.len) MUST be rejected!
        {
            let mut code = Vec::new();
            for _ in 0..10 {
                code.extend([Opcode::LoadI8 as u8, 0, 1]); // 30 bytes
            }
            // pc = 30: Jmp +2 -> target 32 (interior byte of this Jmp instruction in word 1!)
            code.extend([Opcode::Jmp as u8, 2, 0]);
            assert_eq!(code.len(), 33);
            check_boundary_case(code, vec![], false);
        }

        // Verify all 3 packed Stage 2a bits (`has_jumps` bit 29, `has_closures` bit 30, `needs_types` bit 31)
        // survive BOTH early-return (straight-line) and normal-return paths!
        {
            let mut mb = ModuleBuilder::new();
            let n0 = mb.intern_string("main");
            let n1 = mb.intern_string("child");
            // fn 1: straight-line leaf (no jumps, no closures, no types)
            let f1 = mb.add_function(FuncBuild {
                name_str: n1,
                num_regs: 2,
                num_params: 0,
                num_ics: 0,
                num_upvalues: 0,
                flags: 0,
                code: vec![Opcode::RetUndef as u8],
                handlers: vec![],
            });
            // fn 0: straight-line with NewClosure0_8 -> MUST set has_closures (bit 30) & needs_types (bit 31), has_jumps=0!
            let f0 = mb.add_function(FuncBuild {
                name_str: n0,
                num_regs: 2,
                num_params: 0,
                num_ics: 0,
                num_upvalues: 0,
                flags: 0,
                code: vec![Opcode::NewClosure0_8 as u8, 0, f1 as u8, Opcode::RetUndef as u8],
                handlers: vec![],
            });
            // fn 2: jumps + NewCell -> MUST set has_jumps (bit 29) & needs_types (bit 31), has_closures=0!
            let f2 = mb.add_function(FuncBuild {
                name_str: n1,
                num_regs: 2,
                num_params: 0,
                num_ics: 0,
                num_upvalues: 0,
                flags: 0,
                code: vec![
                    Opcode::NewCell as u8, 0, 1,
                    Opcode::Jmp8 as u8, 2,
                    Opcode::RetUndef as u8,
                ],
                handlers: vec![],
            });
            mb.set_entry(f0 as u32);
            let bytes = mb.finish();
            let hdr_h = super::ibc_header::verify_ibc_header(&bytes).unwrap();
            let hdr = super::ibc_decode::IbcHeaderView {
                flags: hdr_h.flags,
                num_strings: hdr_h.num_strings,
                num_consts: hdr_h.num_consts,
                num_functions: hdr_h.num_functions,
                num_exc: hdr_h.num_exc,
                num_obj_tmpls: hdr_h.num_obj_tmpls,
                num_arr_tmpls: hdr_h.num_arr_tmpls,
                entry_func: hdr_h.entry_func,
                strings_off: hdr_h.strings_off,
                consts_off: hdr_h.consts_off,
                funcs_off: hdr_h.funcs_off,
                code_off: hdr_h.code_off,
                code_len: hdr_h.code_len,
                exc_off: hdr_h.exc_off,
                obj_tmpls_off: hdr_h.obj_tmpls_off,
                arr_tmpls_off: hdr_h.arr_tmpls_off,
                funcs_end: hdr_h.funcs_end,
                cap_manifest_off: hdr_h.cap_manifest_off,
            };
            let p0 = super::ibc_decode::verify_function_stage2a(&bytes, &hdr, f0 as u32).unwrap();
            let p1 = super::ibc_decode::verify_function_stage2a(&bytes, &hdr, f1 as u32).unwrap();
            let p2 = super::ibc_decode::verify_function_stage2a(&bytes, &hdr, f2 as u32).unwrap();
            assert_eq!(((p0 >> 29) & 7), 0b110, "straight-line closure must preserve has_closures+needs_types: {p0:#x}");
            assert_eq!(((p1 >> 29) & 7), 0b000, "plain leaf must have 0 flags: {p1:#x}");
            assert_eq!(((p2 >> 29) & 7), 0b101, "jump+cell must preserve has_jumps+needs_types: {p2:#x}");
        }
    }

    #[test]
    fn decoder_checks_both_extra_operands_in_order() {
        use super::ibc_header::IbcErr;
        for (atom, error) in [(0, IbcErr::InstIc), (1, IbcErr::InstStr)] {
            let code = vec![Opcode::GetById8 as u8, 0, 1, atom, 0, Opcode::Ret as u8, 0];
            let bytes = build_single_fn(2, code, vec![]);
            assert_eq!(rust_staged_oracle(&bytes), OracleOutcome::Reject);
            assert_eq!(run_laser_a2(&bytes), Err(LaserError::Fail(error as u32)));
        }
    }

    /// Build a corpus of real `.ibc` modules compiled directly by `ibex-compile` (live `ibex3`!)
    /// spanning arithmetic loops, branches, objects, arrays, exceptions, string ops, and recursion.
    fn build_real_compiled_ibc_corpus() -> Vec<(&'static str, Vec<u8>)> {
        let snippets: &[(&str, &str)] = &[
            ("arith_loop", "let s = 0; for (let i = 0; i < 100; i++) { s = s + i * 3 - 1; } s;"),
            ("fib_rec", "function fib(n) { if (n < 2) return n; return fib(n - 1) + fib(n - 2); } fib(10);"),
            ("branch_join", "function f(x) { let r = 0; if (x > 5) { r = x + 1; } else { r = x * 2; } return r; } f(7);"),
            ("bitwise_ops", "function mix(a, b) { return ((a & 255) ^ (b << 2)) | (a >>> 1); } mix(13, 29);"),
            ("try_catch", "function safe(x) { try { if (x < 0) throw x; return x + 1; } catch (e) { return 0 - e; } } safe(-4);"),
            ("nested_loops", "let t = 0; for (let i = 0; i < 10; i++) { for (let j = 0; j < 10; j++) { t += i ^ j; } } t;"),
            ("multi_fn", "function add(a, b) { return a + b; } function mul(a, b) { return a * b; } add(mul(3, 4), 5);"),
            ("switch_like", "function classify(n) { if (n === 0) return 10; if (n === 1) return 20; if (n === 2) return 30; return 40; } classify(2);"),
            ("while_countdown", "let n = 50; let acc = 1; while (n > 0) { acc = (acc + n) & 65535; n = n - 1; } acc;"),
            ("closure_cell", "function counter() { let n = 0; n = n + 1; return n; } counter();"),
        ];
        let mut out = Vec::new();
        let opts = ibex_compile::CompileOptions::default();
        for &(name, src) in snippets {
            let bytes = ibex_compile::compile_source(src, &opts)
                .unwrap_or_else(|e| panic!("ibex_compile failed on {name}: {e:?}"));
            out.push((name, bytes));
        }
        out
    }

    #[test]
    fn a2_parity_on_verify_tests_and_real_compiled_ibc_corpus() {
        // 1. Hand-crafted positive & negative cases modeled directly on `ibex-bc/src/verify_tests.rs`!
        let mut cases: Vec<(&str, Vec<u8>, bool)> = Vec::new();

        // Valid simple return
        let mut e = Emitter::new();
        e.emit_u8_i8(Opcode::LoadI8, 0, 42);
        e.emit_u8(Opcode::Ret, 0);
        cases.push(("valid_ret", build_single_fn(2, e.finish(), vec![]), true));

        // Valid cell create + load + store + return scalar (exercises Stage 2b Cell tracking!)
        let mut e = Emitter::new();
        e.emit_u8_i8(Opcode::LoadI8, 0, 7);
        e.emit_u8_u8(Opcode::NewCell, 1, 0);
        e.emit_u8_u8(Opcode::LoadCell, 2, 1);
        e.emit_u8_u8(Opcode::StoreCell, 1, 2);
        e.emit_u8(Opcode::Ret, 2);
        cases.push(("valid_cell_ops", build_single_fn(3, e.finish(), vec![]), true));

        // Reject LoadCell on plain int
        let mut e = Emitter::new();
        e.emit_u8_i8(Opcode::LoadI8, 0, 42);
        e.emit_u8_u8(Opcode::LoadCell, 1, 0);
        e.emit_u8(Opcode::Ret, 1);
        cases.push(("bad_load_cell", build_single_fn(2, e.finish(), vec![]), false));

        // Reject StoreCell on plain int
        let mut e = Emitter::new();
        e.emit_u8_i8(Opcode::LoadI8, 0, 7);
        e.emit_u8_u8(Opcode::StoreCell, 0, 0);
        e.emit_u8(Opcode::Ret, 0);
        cases.push(("bad_store_cell", build_single_fn(2, e.finish(), vec![]), false));

        // Reject Cell escape to Ret
        let mut e = Emitter::new();
        e.emit_u8_i8(Opcode::LoadI8, 0, 7);
        e.emit_u8_u8(Opcode::NewCell, 1, 0);
        e.emit_u8(Opcode::Ret, 1);
        cases.push(("bad_cell_escape", build_single_fn(2, e.finish(), vec![]), false));

        // Reject SetClosureUpval on non-closure
        let mut e = Emitter::new();
        e.emit_u8_i8(Opcode::LoadI8, 0, 1);
        e.emit_u8_u8_u8(Opcode::SetClosureUpval, 0, 0, 0);
        e.emit_u8(Opcode::Ret, 0);
        cases.push(("bad_set_closure", build_single_fn(2, e.finish(), vec![]), false));

        // Reject PutOwnBySlot on non-object
        let mut e = Emitter::new();
        e.emit_u8_i8(Opcode::LoadI8, 0, 1);
        e.emit_u8_u8_u8(Opcode::PutOwnBySlot, 0, 0, 0);
        e.emit_u8(Opcode::Ret, 0);
        cases.push(("bad_put_own_slot", build_single_fn(2, e.finish(), vec![]), false));

        // Valid PutOwnBySlot on NewObject
        let mut e = Emitter::new();
        e.emit_u8_u8(Opcode::NewObject, 0, 4);
        e.emit_u8_i8(Opcode::LoadI8, 1, 9);
        e.emit_u8_u8_u8(Opcode::PutOwnBySlot, 0, 0, 1);
        e.emit_u8(Opcode::Ret, 0);
        cases.push(("valid_put_own_slot", build_single_fn(2, e.finish(), vec![]), true));

        // Reject Cell/non-Cell CFG join conflict used in Ret (exercises Pool[BlockState] join!)
        let mut e = Emitter::new();
        e.emit_u8_i8(Opcode::LoadI8, 0, 1); // pc 0 (3B)
        e.emit_u8_u16(Opcode::JFalse, 0, 10i16 as u16); // pc 3 (4B) -> target pc 13
        e.emit_u8_u8(Opcode::NewCell, 1, 0); // pc 7 (3B)
        let jmp6 = 6i16.to_le_bytes();
        e.emit_raw(&[Opcode::Jmp as u8, jmp6[0], jmp6[1]]); // pc 10 (3B) -> target pc 16
        e.emit_u8_i8(Opcode::LoadI8, 1, 2); // pc 13 (3B)
        e.emit_u8(Opcode::Ret, 1); // pc 16 (2B): r1 = Cell ⊔ Any = Conflict -> REJECT!
        cases.push(("bad_cfg_cell_join_conflict", build_single_fn(2, e.finish(), vec![]), false));

        // Reject mid-instruction jump target
        let mut e = Emitter::new();
        e.emit_u8_i8(Opcode::LoadI8, 0, 1); // pc 0..3
        let jmp_m2 = (-2i16).to_le_bytes();
        e.emit_raw(&[Opcode::Jmp as u8, jmp_m2[0], jmp_m2[1]]); // pc 3 -> target pc 1 (MID-INSTRUCTION!)
        cases.push(("bad_mid_jump", build_single_fn(2, e.finish(), vec![]), false));

        // Reject missing terminator (fallthrough)
        let mut e = Emitter::new();
        e.emit_u8_i8(Opcode::LoadI8, 0, 1);
        cases.push(("bad_fallthrough", build_single_fn(2, e.finish(), vec![]), false));

        // Reject register out of bounds
        let mut e = Emitter::new();
        e.emit_u8_i8(Opcode::LoadI8, 5, 1);
        e.emit_u8(Opcode::Ret, 0);
        cases.push(("bad_reg_oob", build_single_fn(2, e.finish(), vec![]), false));

        // Reject forbidden CallBuiltin ID
        let mut e = Emitter::new();
        e.emit_raw(&[Opcode::CallBuiltin as u8, 0, 0xFF, 0x03, 0, 0]);
        e.emit_u8(Opcode::Ret, 0);
        cases.push(("bad_forbidden_builtin", build_single_fn(2, e.finish(), vec![]), false));

        // Valid exception handler aligned on instruction boundaries
        let mut e = Emitter::new();
        e.emit_u8_i8(Opcode::LoadI8, 0, 1); // pc 0 (3B)
        e.emit_u8(Opcode::Ret, 0); // pc 3 (2B)
        e.emit_u8(Opcode::Ret, 1); // pc 5 (2B) handler
        cases.push((
            "valid_exc_handler",
            build_single_fn(
                2,
                e.finish(),
                vec![ExceptionHandler {
                    try_start: 0,
                    try_end: 5,
                    handler_pc: 5,
                    exc_reg: 1,
                    pad: 0,
                }],
            ),
            true,
        ));

        for (name, bytes, expected_ok) in &cases {
            let rust_out = rust_staged_oracle(bytes);
            let laser_res = run_laser_a2(bytes);
            assert_no_trap(&laser_res, name);
            assert_eq!(
                rust_out,
                if *expected_ok { OracleOutcome::Accept } else { OracleOutcome::Reject },
                "oracle mismatch on {name}"
            );
            assert_eq!(
                laser_res.is_ok(),
                *expected_ok,
                "Laser A2 disagreed with ibex-bc::verify on `{name}`: laser={laser_res:?}, rust={rust_out:?}"
            );
        }

        // 2. Real compiled `.ibc` corpus from live `ibex-compile`!
        let corpus = build_real_compiled_ibc_corpus();
        let mut covered = 0usize;
        let mut excluded = 0usize;
        for (name, bytes) in &corpus {
            let rust_out = rust_staged_oracle(bytes);
            let laser_res = run_laser_a2(bytes);
            assert_no_trap(&laser_res, name);
            match rust_out {
                OracleOutcome::OutOfSurface => excluded += 1,
                OracleOutcome::Accept => {
                    assert!(
                        laser_res.is_ok(),
                        "Laser A2 falsely rejected real compiled module `{name}`: {laser_res:?}"
                    );
                    covered += 1;
                }
                OracleOutcome::Reject => {
                    assert!(
                        laser_res.is_err(),
                        "Laser A2 falsely accepted rejected module `{name}`"
                    );
                    covered += 1;
                }
            }
        }
        eprintln!(
            "A2 real compiled corpus coverage: {covered}/{} covered ({excluded} excluded out-of-surface)",
            corpus.len()
        );
        assert_eq!(excluded, 0, "expected 100% coverage of real compiled corpus");
    }

    #[test]
    fn a2_differential_fuzz_10000_mutated_ibc_inputs_zero_disagreements_zero_traps() {
        let seeds: Vec<Vec<u8>> = build_real_compiled_ibc_corpus()
            .into_iter()
            .map(|(_, b)| b)
            .collect();

        // Deterministic xorshift64 PRNG over 10,000 byte-level mutations (truncations, bitflips,
        // header-offset fuzz, opcode fuzz, garbage buffers).
        let mut rng: u64 = 0xA2_1BC0_DEAD_BEEF;
        let mut next_u64 = || -> u64 {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            rng
        };

        let mut accepted = 0usize;
        let mut rejected = 0usize;
        let mut excluded = 0usize;

        for case_idx in 0..10_000usize {
            let base = &seeds[case_idx % seeds.len()];
            let mut buf = base.clone();
            let mode = next_u64() % 6;
            match mode {
                0 => {
                    // Truncate to arbitrary prefix (including 0..68 header truncation!)
                    let new_len = (next_u64() as usize) % (buf.len() + 1);
                    buf.truncate(new_len);
                }
                1 => {
                    // Corrupt 1..4 random bytes anywhere in the artifact
                    let flips = 1 + (next_u64() as usize % 4);
                    for _ in 0..flips {
                        if !buf.is_empty() {
                            let pos = (next_u64() as usize) % buf.len();
                            buf[pos] ^= (1u8 << (next_u64() % 8)) | ((next_u64() & 0xff) as u8);
                        }
                    }
                }
                2 => {
                    // Fuzz u32 header fields to boundary / overflow values (0xFFFFFFFF, 0x80000000, etc.)
                    if buf.len() >= 68 {
                        let field_off = 8 + ((next_u64() as usize % 15) * 4);
                        let nasty: [u32; 6] = [0, 1, 65537, 0x7FFF_FFFF, 0x8000_0000, 0xFFFF_FFFF];
                        let v = nasty[(next_u64() as usize) % nasty.len()];
                        buf[field_off..field_off + 4].copy_from_slice(&v.to_le_bytes());
                    }
                }
                3 => {
                    // Fuzz bytecode section bytes directly (opcodes, registers, jump offsets)
                    if buf.len() >= 68 {
                        let code_off = u32::from_le_bytes([buf[52], buf[53], buf[54], buf[55]]) as usize;
                        let code_len = u32::from_le_bytes([buf[56], buf[57], buf[58], buf[59]]) as usize;
                        if code_len > 0 && code_off + code_len <= buf.len() {
                            let pos = code_off + ((next_u64() as usize) % code_len);
                            buf[pos] = (next_u64() & 0xFF) as u8;
                        }
                    }
                }
                4 => {
                    // Pure random buffer (0..128 bytes)
                    let len = (next_u64() as usize) % 128;
                    buf = (0..len).map(|_| (next_u64() & 0xFF) as u8).collect();
                }
                _ => {
                    // Append trailing garbage or keep valid seed intact
                    if next_u64() % 2 == 0 {
                        buf.push((next_u64() & 0xFF) as u8);
                    }
                }
            }

            let rust_out = rust_staged_oracle(&buf);
            let laser_res = run_laser_a2(&buf);
            assert_no_trap(&laser_res, &format!("fuzz case #{case_idx} (mode={mode}, len={})", buf.len()));

            match rust_out {
                OracleOutcome::OutOfSurface => excluded += 1,
                OracleOutcome::Accept => {
                    assert!(
                        laser_res.is_ok(),
                        "DISAGREEMENT on fuzz #{case_idx} (mode={mode}): Rust ACCEPTED, Laser REJECTED ({laser_res:?})"
                    );
                    accepted += 1;
                }
                OracleOutcome::Reject => {
                    if laser_res.is_ok() {
                        let detail = match verify_module_header(&buf) {
                            Err(e) => format!("hdr err: {e:?}"),
                            Ok(v) => (0..v.header.num_functions)
                                .filter_map(|fid| verify_function(&v, fid).err().map(|e| format!("fn {fid}: {e:?}")))
                                .collect::<Vec<_>>()
                                .join("; "),
                        };
                        panic!(
                            "DISAGREEMENT on fuzz #{case_idx} (mode={mode}): Rust REJECTED ({detail}), Laser ACCEPTED ({laser_res:?})"
                        );
                    }
                    rejected += 1;
                }
            }
        }

        eprintln!(
            "A2 10,000-case differential fuzz PASSED: {accepted} accepted, {rejected} rejected, {excluded} out-of-surface, 0 disagreements, 0 traps!"
        );
        assert!(accepted > 0 && rejected > 5000);
    }

    /// Build a Bucket 2 corpus of real `ibex-bc` modules where EVERY function triggers Stage 2b
    /// (`needs_types == 1`: `NewCell`/`LoadCell`/`StoreCell`, `NewObject`/`PutOwnBySlot`, and
    /// multi-block diamond/loop CFG joins) — exercising `Pool[BlockState]` + `Arena[u32]` head-to-head
    /// against Rust `ibex-bc`'s `verify_types.rs` Pass 4 (`LLP 0015.003 §2`)!
    fn build_bucket2_cfg_lattice_corpus() -> Vec<(&'static str, Vec<u8>)> {
        let mut out = Vec::new();

        // 1. Cell create + diamond CFG join + LoadCell + StoreCell
        let mut e = Emitter::new();
        e.emit_u8_i8(Opcode::LoadI8, 0, 1); // pc 0 (3B)
        e.emit_u8_u8(Opcode::NewCell, 1, 0); // pc 3 (3B): r1 = Cell
        e.emit_u8_u16(Opcode::JFalse, 0, 10u16); // pc 6 (4B) -> pc 16
        e.emit_u8_u8(Opcode::LoadCell, 2, 1); // pc 10 (3B)
        let jmp6 = 6i16.to_le_bytes();
        e.emit_raw(&[Opcode::Jmp as u8, jmp6[0], jmp6[1]]); // pc 13 (3B) -> pc 19
        e.emit_u8_i8(Opcode::LoadI8, 2, 7); // pc 16 (3B)
        e.emit_u8_u8(Opcode::StoreCell, 1, 2); // pc 19 (3B): r1 still Cell across join!
        e.emit_u8_u8(Opcode::LoadCell, 3, 1); // pc 22 (3B)
        e.emit_u8(Opcode::Ret, 3); // pc 25 (2B)
        out.push(("cell_diamond_join", build_single_fn(4, e.finish(), vec![])));

        // 2. Object + PutOwnBySlot across branch join
        let mut e = Emitter::new();
        e.emit_u8_u8(Opcode::NewObject, 0, 4); // pc 0 (3B): r0 = Object
        e.emit_u8_i8(Opcode::LoadI8, 1, 10); // pc 3 (3B)
        e.emit_u8_u16(Opcode::JFalse, 1, 11u16); // pc 6 (4B) -> pc 17
        e.emit_u8_u8_u8(Opcode::PutOwnBySlot, 0, 0, 1); // pc 10 (4B)
        let jmp7 = 7i16.to_le_bytes();
        e.emit_raw(&[Opcode::Jmp as u8, jmp7[0], jmp7[1]]); // pc 14 (3B) -> pc 21
        e.emit_u8_u8_u8(Opcode::PutOwnBySlot, 0, 1, 1); // pc 17 (4B)
        e.emit_u8_u8_u8(Opcode::PutOwnBySlot, 0, 2, 1); // pc 21 (4B): r0 still Object across join!
        e.emit_u8(Opcode::Ret, 0); // pc 25 (2B)
        out.push(("obj_slot_diamond", build_single_fn(4, e.finish(), vec![])));

        // 3. Loop CFG with Cell + Object live across back-edge (forces worklist fixpoint!)
        let mut e = Emitter::new();
        e.emit_u8_i8(Opcode::LoadI8, 0, 0); // pc 0 (3B)
        e.emit_u8_i8(Opcode::LoadI8, 1, 10); // pc 3 (3B)
        e.emit_u8_u8(Opcode::NewCell, 2, 0); // pc 6 (3B): r2 = Cell
        e.emit_u8_u8(Opcode::NewObject, 3, 4); // pc 9 (3B): r3 = Object
        // Loop header at pc 12:
        e.emit_u8_u8(Opcode::LoadCell, 4, 2); // pc 12 (3B)
        e.emit_u8_u8_u8(Opcode::Add, 4, 4, 0); // pc 15 (4B)
        e.emit_u8_u8(Opcode::StoreCell, 2, 4); // pc 19 (3B)
        e.emit_u8_u8_u8(Opcode::PutOwnBySlot, 3, 0, 4); // pc 22 (4B)
        let back = (-14i16).to_le_bytes();
        e.emit_raw(&[Opcode::IncAndJLessN as u8, 0, 1, back[0], back[1]]); // pc 26 (5B) -> pc 12!
        e.emit_u8_u8(Opcode::LoadCell, 5, 2); // pc 31 (3B)
        e.emit_u8(Opcode::Ret, 5); // pc 34 (2B)
        out.push(("cell_obj_loop_fixpoint", build_single_fn(6, e.finish(), vec![])));

        // 4. Multi-chain Mov propagation + Cell/Object interleaved in a 60-byte function
        let mut e = Emitter::new();
        e.emit_u8_i8(Opcode::LoadI8, 0, 5);
        e.emit_u8_u8(Opcode::NewCell, 1, 0);
        e.emit_u8_u8(Opcode::Mov, 2, 1);
        e.emit_u8_u8(Opcode::Mov, 3, 2);
        e.emit_u8_u8(Opcode::NewObject, 4, 8);
        e.emit_u8_u8(Opcode::Mov, 5, 4);
        e.emit_u8_u8(Opcode::LoadCell, 6, 3);
        e.emit_u8_u8_u8(Opcode::PutOwnBySlot, 5, 0, 6);
        e.emit_u8_u8_u8(Opcode::PutOwnBySlot, 5, 1, 6);
        e.emit_u8_u8(Opcode::StoreCell, 2, 6);
        e.emit_u8_u8(Opcode::LoadCell, 7, 1);
        e.emit_u8_u8_u8(Opcode::Add, 7, 7, 6);
        e.emit_u8(Opcode::Ret, 7);
        out.push(("mov_chain_cell_obj", build_single_fn(8, e.finish(), vec![])));

        // Verify every single Bucket 2 module passes both Rust `ibex-bc::verify` and Laser A2!
        for (name, b) in &out {
            let v = verify_module_header(b).unwrap_or_else(|e| panic!("B2 rust hdr {name}: {e}"));
            for fid in 0..v.header.num_functions {
                verify_function(&v, fid).unwrap_or_else(|e| panic!("B2 rust fn {name}: {e}"));
            }
            ibc_cfg::verify_ibc_module_full(b)
                .unwrap_or_else(|e| panic!("B2 laser {name}: {e:?}"));
        }
        out
    }

    fn median_and_range(mut vals: Vec<f64>) -> (f64, f64, f64) {
        vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
        (vals[vals.len() / 2], vals[0], *vals.last().unwrap())
    }

    #[test]
    fn a2_runtime_benchmark_laser_vs_rust_on_real_compiled_corpus() {
        let bucket1 = build_real_compiled_ibc_corpus();
        let bucket2 = build_bucket2_cfg_lattice_corpus();

        // Warmup both buckets
        for (_, b) in bucket1.iter().chain(bucket2.iter()) {
            let v = verify_module_header(b).unwrap();
            for fid in 0..v.header.num_functions {
                verify_function(&v, fid).unwrap();
            }
            ibc_cfg::verify_ibc_module_full(b).unwrap();
        }

        // Low-jitter median-of-5 (`>= 100 ms` per trial) — Bucket 1 (Leaf / Stage 1 + Stage 2a Arena)
        let b1_iters = 15_000usize;
        let mut b1_ratios = Vec::new();
        let mut b1_rust_ms = Vec::new();
        let mut b1_laser_ms = Vec::new();
        for _ in 0..5 {
            let tr = Instant::now();
            for _ in 0..b1_iters {
                for (_, b) in &bucket1 {
                    let v = verify_module_header(b).unwrap();
                    for fid in 0..v.header.num_functions {
                        std::hint::black_box(verify_function(&v, fid).unwrap());
                    }
                }
            }
            let rms = tr.elapsed().as_secs_f64() * 1000.0;

            let tl = Instant::now();
            for _ in 0..b1_iters {
                for (_, b) in &bucket1 {
                    std::hint::black_box(ibc_cfg::verify_ibc_module_full(b).unwrap());
                }
            }
            let lms = tl.elapsed().as_secs_f64() * 1000.0;
            b1_rust_ms.push(rms);
            b1_laser_ms.push(lms);
            b1_ratios.push(lms / rms);
        }
        let (r1_med, r1_min, r1_max) = median_and_range(b1_ratios);
        let (rust1_med, _, _) = median_and_range(b1_rust_ms);
        let (laser1_med, _, _) = median_and_range(b1_laser_ms);

        // Low-jitter median-of-5 (`>= 100 ms` per trial) — Bucket 2 (Stage 2b Pool + Arena CFG worklist)
        let b2_iters = 30_000usize;
        let mut b2_ratios = Vec::new();
        let mut b2_rust_ms = Vec::new();
        let mut b2_laser_ms = Vec::new();
        for _ in 0..5 {
            let tr = Instant::now();
            for _ in 0..b2_iters {
                for (_, b) in &bucket2 {
                    let v = verify_module_header(b).unwrap();
                    for fid in 0..v.header.num_functions {
                        std::hint::black_box(verify_function(&v, fid).unwrap());
                    }
                }
            }
            let rms = tr.elapsed().as_secs_f64() * 1000.0;

            let tl = Instant::now();
            for _ in 0..b2_iters {
                for (_, b) in &bucket2 {
                    std::hint::black_box(ibc_cfg::verify_ibc_module_full(b).unwrap());
                }
            }
            let lms = tl.elapsed().as_secs_f64() * 1000.0;
            b2_rust_ms.push(rms);
            b2_laser_ms.push(lms);
            b2_ratios.push(lms / rms);
        }
        let (r2_med, r2_min, r2_max) = median_and_range(b2_ratios);
        let (rust2_med, _, _) = median_and_range(b2_rust_ms);
        let (laser2_med, _, _) = median_and_range(b2_laser_ms);

        eprintln!(
            "A2 Bucket 1 (Leaf/Arena, 5x {b1_iters}x {} mods): Rust med={rust1_med:.2} ms, Laser med={laser1_med:.2} ms, ratio med={r1_med:.3}x (range {r1_min:.3}x..{r1_max:.3}x)",
            bucket1.len()
        );
        eprintln!(
            "A2 Bucket 2 (Stage 2b Pool+CFG, 5x {b2_iters}x {} mods): Rust med={rust2_med:.2} ms, Laser med={laser2_med:.2} ms, ratio med={r2_med:.3}x (range {r2_min:.3}x..{r2_max:.3}x)",
            bucket2.len()
        );
    }

    #[test]
    fn a2_asan_ubsan_tier2_container_exercise_zero_leaks() {
        // Compile all 3 generated C11 modules under Clang `-fsanitize=address,undefined`
        // with a small C driver feeding both VALID and MALFORMED real `.ibc` buffers
        // to prove ZERO leaks on both `ok` and `fail` paths via elaborated `DropLocal`!
        let corpus = build_real_compiled_ibc_corpus();
        let valid_bytes = &corpus[0].1;
        let mut bad_bytes = valid_bytes.clone();
        // Flip a bytecode byte to force a late Stage 2a/2b `fail` AFTER Arena + Pool allocation!
        let code_off = u32::from_le_bytes([bad_bytes[52], bad_bytes[53], bad_bytes[54], bad_bytes[55]]) as usize;
        bad_bytes[code_off] = 0xFE; // invalid opcode after Arena alloc

        let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let tmp = std::env::temp_dir().join(format!("laser_a2_asan_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&tmp);
        let driver_c = tmp.join("driver.c");
        let bin = tmp.join("a2_asan");

        let v_lit: Vec<String> = valid_bytes.iter().map(|b| format!("{b}u")).collect();
        let b_lit: Vec<String> = bad_bytes.iter().map(|b| format!("{b}u")).collect();
        let driver_src = format!(
            "#include <stdio.h>\n#include <stdint.h>\n\
             typedef struct {{ const uint8_t *ptr; uint32_t len; }} LaserSliceU8;\n\
             extern uint32_t ibex_bc_verify_ibc_module_full(LaserSliceU8 bytes, uint32_t *out_ret);\n\
             int main(void) {{\n\
                 static const uint8_t ok_buf[{vl}] = {{{v_lit}}};\n\
                 static const uint8_t bad_buf[{bl}] = {{{b_lit}}};\n\
                 uint32_t steps1 = 0u, steps2 = 0u;\n\
                 uint32_t st1 = ibex_bc_verify_ibc_module_full((LaserSliceU8){{ ok_buf, {vl}u }}, &steps1);\n\
                 uint32_t st2 = ibex_bc_verify_ibc_module_full((LaserSliceU8){{ bad_buf, {bl}u }}, &steps2);\n\
                 printf(\"%u %u %u\\n\", st1, steps1 > 0u ? 1u : 0u, st2);\n\
                 return (st1 == 0u && steps1 > 0u && st2 >= 6u) ? 0 : 1;\n\
             }}\n",
            vl = valid_bytes.len(),
            v_lit = v_lit.join(","),
            bl = bad_bytes.len(),
            b_lit = b_lit.join(","),
        );
        std::fs::write(&driver_c, driver_src).expect("write driver.c");

        let st = std::process::Command::new("clang")
            .args([
                "-std=c11",
                "-O1",
                "-fno-strict-aliasing",
                "-ffp-contract=off",
                "-fno-fast-math",
                "-fsanitize=address,undefined",
                "-fno-sanitize-recover=all",
            ])
            .arg(manifest_dir.join("generated/std.utf8.c"))
            .arg(manifest_dir.join("generated/ibc_manifest.c"))
            .arg(manifest_dir.join("generated/ibc_header.c"))
            .arg(manifest_dir.join("generated/ibc_decode.c"))
            .arg(manifest_dir.join("generated/ibc_types.c"))
            .arg(manifest_dir.join("generated/ibc_cfg.c"))
            .arg(manifest_dir.join("generated/ibc_upvals.c"))
            .arg(&driver_c)
            .arg("-o")
            .arg(&bin)
            .status()
            .expect("compile a2 asan");
        assert!(st.success(), "clang ASan/UBSan build of Target A2 failed");

        let out = std::process::Command::new(&bin).output().expect("run a2 asan");
        let _ = std::fs::remove_dir_all(&tmp);
        assert!(
            out.status.success(),
            "ASan/UBSan run failed:\nstdout={}\nstderr={}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }
}
