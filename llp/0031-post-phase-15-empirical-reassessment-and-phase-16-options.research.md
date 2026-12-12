# LLP 0031 — Post-Phase-15 Empirical Reassessment and Phase 16 Options

**Type:** Research
**Status:** Draft
**Systems:** Compiler, Verification, Codegen, Runtime, Ibex3
**Author:** Charlie Cheever (with Antigravity)
**Date:** 2026-12-12
**Related:** [LLP 0011](0011-laser-v2-ibex3-systems-partner.rfc.md), [LLP 0011.000](0011.000-laser-v2-core-spec.spec.md), [LLP 0029.000](0029.000-phase-14-plan.rfc.md), [LLP 0030](0030-post-phase-14-empirical-reassessment-and-phase-15-options.research.md), [LLP 0030.000](0030.000-phase-15-plan.rfc.md)

---

## 1. Where Things Stand After Phase 15 (`[observed]`)

As of 2026-12-12 (`ccheever/laser@f184c85e`, `expo/ibex@1ec0528`), Laser v2 has shipped **14 squash-merged PRs on `expo/ibex`**, **7/7 CI green**, with **`lean/` 100% frozen (`0` lines touched since Phase 6)** and Verus `crates/ibex-bc/src/verify_core.rs` (`285` obligations) **100% untouched & authoritative**:

1. **Cumulative Production `unsafe` Eliminated in `expo/ibex` Across Phases 12–15 (`-77` net prod `unsafe` tokens):**
   - `ibex-seam` (`default = ["laser-seam"]`): `101/101` Lean, `0` checks emitted (`-9` `unsafe`, `-136` LOC deleted in Phase 13).
   - `ibex-bc` Stage 1 (`default = ["laser-bc-stage1"]`): strictly 3 C files (`std.utf8.c`, `ibc_manifest.c`, `ibc_header.c`), `226/226` Lean; opt-in Stage 2 (`laser-bc-verify`) runs at **`0.941×–0.947×` Rust** (`743/743` Lean, `7,631/7,631` exact parity).
   - `ibex-vm` (`default = ["laser-vm-simd"]`): Two-TU `vm_simd.c` + x86_64 `-mavx2` `vm_simd_avx2.c` (`157/157` Lean, `0` checks emitted) graduated **7 of 8** SIMD functions in `simd.rs` + `json_helpers::scan_json_string_ascii` (`-10` Phase 12, `-6` Phase 13, `-52` Phase 15 = **`-68` net `unsafe` in `ibex-vm`**; `simd.rs` shrunk from `1,460 → 962` LOC, end-to-end VM workloads improved `0.890×–0.971×`!).
2. **What Remains of Handwritten SIMD / Arch `unsafe` Across ALL of `expo/ibex` (`[observed]`):**
   A full workspace grep across `expo/ibex/crates/*/src/` (`_mm_*`, `_mm256_*`, `vld1q_*`, `target_feature`, `core::arch::`) reveals that **almost the entire pure-kernel SIMD `unsafe` surface in `expo/ibex` is now gone**, leaving ONLY:
   - **`ibex-vm/src/simd.rs::equal_u8_u16_le_simd` (`6` prod `unsafe` tokens, `2` `unsafe fn`s + `4` `unsafe {}` blocks, ~80 LOC):** The **LAST** remaining handwritten SSE2 + NEON SIMD function in `ibex-vm/src/simd.rs`! (The only other `unsafe` in `simd.rs` are `to_int32` ARMv8.3-A `fjcvtzs` inline asm (`4` tokens) and `find_u16_simd`'s audited `from_raw_parts` cast (`1` token).)
   - **`ibex-vm/src/json_helpers.rs::bytes_eq_short` (`1` prod `unsafe` block, `38` LOC):** Manual `read_unaligned` `u64`/`u32` byte-slice compare (not SIMD; pure safe `a == b` comparison candidate if LLVM matches).
   - **`ibex-heap/src/shared_mem.rs` (`asm!`) & `ibex-ts/src/emit_c_{simd,sha256}.rs` (C string templates emitted by `.ibx.ts`):** Not Laser targets.
   - All other high-`unsafe` files in `expo/ibex` (`slow.rs`, `fast_host_*.rs`, `object.rs`, `gc.rs`, `views.rs`, `c_leaf*.rs`) are GC heap/cage pointer dereferences and VM host-FFI glue, not standalone slice kernels.

3. **Major New External Development (`[observed]` at `19:41` today):**
   - Sibling experimental worktree `/home/ccheever/projects/laser3` just completed **Milestone 22** and published **`docs/laser3-handoff.md` (`fdcea6a5`, "Hand off the Laser 3 experiments for consolidation after milestone 22")**!
   - `laser3` explicitly stopped work and handed off three separable, battle-tested compiler advances for consolidation onto `main` (noting `main` has the broader 7-module A2 verifier and 14 merged `expo/ibex` PRs, so changes MUST be ported cleanly at source level onto `main`, never blindly merged):
     1. **Compositional Aggregate Ownership (`aa1aafce`, ~900 LOC across `aggregates.rs`, `constructors.rs`, `moves.rs`, `ownership_tests.rs`, `laws.rs`, `drops.rs`):** Tracks `LinearProtocol` and `AffineRaii` moves cleanly through nested `record`s, `sum`s, `match` payload unpacking, constructor `move` fields, and `try`/early-exit paths with `0` changes to existing `Checker.lean`/`Soundness.lean` (plus optional standalone `FrameProtocol.lean` or `0` lines in `lean/`!).
     2. **Safe Byte-Slice Queries (`a7391762` + `c129fc45` + `3fa8fbdb`):** `Slice[u8].equals(other)` (`memcmp` / 3-point `< 4 B` fast path, empty-null-safe) and `Slice[u8].find_byte(b)` (`memchr` / freestanding loop), plus `http1_parse.lsr` header-matching & blank-line speedups (`31/31` Lean, `0` checks emitted).
     3. **Resident Checked Build Worker (`worker.rs` + `worker/*.rs`, ~2,440 LOC + `ibex3-laser3/crates/ibex-compiler-cli/src/laser_dev.rs`):** Larger multi-phase integration (`ibex3c laser-dev`, resident Clang, root trimming, parallel audit).

---

## 2. Candidate Phase 16 Tracks & Trade-Off Matrix (`[inferred]`)

| Track | Scope | `lean/` Delta | Concrete Payoff | Risk / Trade-off |
|---|---|---:|---|---|
| **Track 16.A — Finish `ibex-vm/src/simd.rs` (`equal_u8_u16_le_simd` via `v256_zext_u8_u16` + `v256_all_highbit` + safe SWAR `< 32 B`)** | Add 2 pure `v256` builtins (`v256_zext_u8_u16(v128) -> v256` = single AVX2 `_mm256_cvtepu8_epi16` `vpmovzxbw` / SSE2+NEON `{zext_lo, zext_hi}`, and `v256_all_highbit(v256) -> bool` = `_mm256_movemask_epi8(v) == -1` / `v128_all_highbit(and(lo, hi))`) — `0` new `IrStmt`s, `0` lines in `lean/`! Upgrade `vm_simd.lsr::equal_u8_u16_le` to `32 B`-step (2×`v256` = 64 UTF-16LE bytes/iter, 16-char first fast check) + safe `u64` SWAR for `< 32` chars (`< 16` or `< 32` empirically chosen!) in `simd.rs`. Graduate ONLY if it clears the same strict Phase 15 gate (short `<= +2 ns`, `64 B–64 KiB` `<= 1.00×`, SSE2 baseline guard `<= 1.05×`, mixed-width `String` equality e2e non-regression). | **`0` lines!** | Deletes the **FINAL** handwritten SSE2 + NEON SIMD module (`mod x86` + `mod neon`, **`-6` prod `unsafe` tokens, ~`-90` LOC**) from `ibex-vm/src/simd.rs` — achieving **ZERO handwritten SIMD intrinsics remaining anywhere in `ibex-seam`, `ibex-bc`, or `ibex-vm`!** (Only ARMv8.3-A `fjcvtzs` inline asm and 1 `from_raw_parts` cast remain in `simd.rs`!) | Phase 13 held `equal_u8_u16_le` because SSE2-vs-SSE2 paid `+3.5–4.4 ns` at `16–64 B`; with AVX2 `vpmovzxbw` (2× wider!) + `u64` SWAR for `< 32` chars (`16..31` chars = 2–4 `u64` comparisons!) + `#[inline]` FFI wrappers, medium/long (`>= 64` chars) should drop to **`~0.50×–0.70×`**, while `16..31` chars must be measured honestly! |
| **Track 16.B — Consolidate `laser3`'s Compositional Aggregate Ownership (`aa1aafce`, Compiler-Only, `0` Lines in `lean/`)** | Port `laser3`'s clean topological aggregate resolver (`aggregates.rs`), owned constructor lowering (`constructors.rs` requiring explicit `move` on owned fields), and place-transfer ownership checker (`moves.rs` + `ownership_tests.rs` + `laws.rs`/`drops.rs` integration) onto `main` — strictly preserving ALL of `main`'s existing `Arena::{clear,fill}`, `v256`, `Slice`, `Pool`, `SharedBytes`, and `FrameBuffer` laws with `0` lines touched in `lean/`. | **`0` lines!** (defer optional `FrameProtocol.lean`) | Closes one of Laser v2's largest remaining language-semantics gaps (records/sums/matches carrying `LinearProtocol` and `AffineRaii` payloads cleanly, with zero hidden drop flags) and begins structured consolidation of `laser3`'s handoff while `main` and `laser3` are fresh! | Touches `laser-ir/src/{laws,drops,elaborate,types}.rs` + `laser-emit-c/src/{emit,ffi}.rs` (~20 files). Needs careful reconciliation with `main`'s Phase 7–15 additions (`ArenaClear`, `ArenaFill`, `v256`, shared error-cleanup `_laser_error_N:`). |
| **Track 16.C — `laser3` Safe Byte Queries (`Slice[u8].equals` + `Slice[u8].find_byte`) & Target B `http1_parse.lsr` Speedup (`a7391762` + `c129fc45` + `3fa8fbdb`)** | Port `Slice[u8].equals(other)` (`laser_rt_bytes_equal`, empty-null-safe) and `Slice[u8].find_byte(b)` (`laser_rt_find_byte`) + `http1_parse.lsr` `match_route_spans` / `header_eq_ci` / blank-line fast check + `std/fmt_bytes.lsr` tests (`0` lines in `lean/`). | **`0` lines!** | Clean ~200-LOC stdlib/Target B speedup + eliminates redundant manual loops in `std/fmt_bytes.lsr` and `http1_parse.lsr`. | Internal Laser target (not directly consumed by `expo/ibex`, though `laser_rt.h` grows by ~25 lines). |
| **Track 16.D — Compiler Hygiene (`laser-pilot/src/lib.rs` `1,336` LOC split)** | Extract `BuiltinCall` execution + pure SIMD/numeric evaluator (`~300` LOC) from `crates/laser-pilot/src/lib.rs` (`1,336` LOC, currently the largest Rust file in `laser`) into `crates/laser-pilot/src/eval_builtins.rs`. | **`0` lines!** | Drops the largest source file in `laser` from `1,336` -> `~1,000` LOC before adding more builtins or ownership rules. | Pure housekeeping (~20 min). |
| **Track 16.E — Defer `laser3` Resident Worker (`worker.rs` + `ibex3c laser-dev`) to Phase 17+** | `worker.rs` + `worker/*.rs` + `ibex-compiler-cli/src/laser_dev.rs` is ~3,000 LOC across two repos with custom Clang worker protocol and root-trimming emission. | `0` lines | Keeps Phase 16 cohesive and avoids mixing language/SIMD semantics with build-daemon infrastructure. | Deferred to dedicated Phase 17 once aggregate ownership lands cleanly. |

---

## 3. Open Questions for the Blind Panel

1. **Direction & Scoping for Phase 16:**
   - Which combination makes the strongest, cleanest Phase 16?
     - **Proposal (recommended):** **Step 16.0** (`laser-pilot/src/lib.rs` -> `eval_builtins.rs` split, `1,336 -> ~1,000` LOC) + **Step 16.1** (**Track 16.A**: 2 pure builtins `v256_zext_u8_u16` & `v256_all_highbit` -> upgrade `vm_simd.lsr::equal_u8_u16_le` to AVX2 `vpmovzxbw` + safe Rust `< 32`-char SWAR -> conditionally graduate the **last** handwritten SIMD kernel in `ibex-vm/src/simd.rs` for **0 handwritten SIMD intrinsics remaining across `ibex-seam` + `ibex-bc` + `ibex-vm`!**) + **Step 16.2** (**Track 16.B**: consolidate `laser3@aa1aafce`'s compositional aggregate ownership — `aggregates.rs`, `constructors.rs`, `moves.rs`, `ownership_tests.rs` — onto `main` with `0` lines in `lean/`).
     - Or should **Track 16.B (aggregate ownership)** be its own focused phase (pairing 16.0 + 16.1 + 16.C `http1_parse`/`Slice.equals`, deferring 16.B to Phase 17), OR should **Track 16.A** be cut in favor of **16.B + 16.C**?
2. **Track 16.A (`equal_u8_u16_le` via AVX2 `vpmovzxbw` + safe SWAR) — Feasibility & Soundness:**
   - Can safe Rust SWAR (`u64` loading 4 bytes of `one` widened via bit-spread or 4-lane `u16` compare against `u64` from `two_le`!) match or stay within `<= +2 ns` of incumbent SSE2 at `16..31` chars (`32..62 B` of `two_le`), OR is a `16..31`-char SWAR loop still `> 2 ns` slower than inline SSE2 (`2.5–3.3 ns`)?
   - For the `v256` kernel (`>= 32` chars, or `>= 16` chars): using `v256_zext_u8_u16(v128) -> v256` (`_mm256_cvtepu8_epi16` on AVX2; `{ v128_zext_lo_u8_u16(v), v128_zext_hi_u8_u16(v) }` on SSE2/NEON) + `v256_all_highbit(v256) -> bool` (`(uint32_t)_mm256_movemask_epi8(v) == 0xFFFFFFFFu` on AVX2; `v128_all_highbit(v128_and(v.lo, v.hi))` on SSE2/NEON):
     - Note `two_le.len == one.len * 2` requires **1 GiB narrow / 2 GiB wide** paired chunking (`CHUNK_1G = 1 << 30` bytes of `one`, `2 << 30` bytes of `two_le`)!
     - What subtle pitfalls exist in `v256_zext_u8_u16` (mixed `v128 -> v256` signature, scalar fallback, Pilot `Val::V128 -> Val::V256`, Lean single-IV `j2 = i + i` bounds proof at `32`-char / `64`-byte strides)?
3. **Track 16.B (`laser3@aa1aafce` Aggregate Ownership Consolidation) — Reconciliation & Soundness Traps:**
   - Spot-check `laser3`'s `aggregates.rs`, `constructors.rs`, `moves.rs`, `laws.rs`, `drops.rs` against `main` (`f184c85e`):
     - What specific interactions with `main`'s post-`af805db5` features (`ArenaClear`, `ArenaFill`, `v256`/`v128` bans in records/sums, shared `_laser_error_N:` cleanup blocks, spilled-arena `move`-then-trap nulling in `emit_stmt.rs:79`, `Sum`/`Record` C drops for `AffineRaii` payloads!) could break or silently leak/double-free if ported naively?
     - Notice: does `laser3@aa1aafce` auto-drop an `AffineRaii` field INSIDE a `Record` or `Sum` (e.g. `record Box { a: Arena[u32] }`) via generated C destructor functions, or does it only track ownership & forbid silent drops of `LinearProtocol` while still needing explicit C drop synthesis for `AffineRaii` records/sums? **Spot-check `laser3`'s `emit.rs`/`emit_stmt.rs`!**
4. **`bytes_eq_short` in `ibex-vm/src/json_helpers.rs` (`1` `unsafe` block):**
   - Quick sanity check: is replacing `json_helpers.rs::bytes_eq_short` with safe `a == b` worth checking opportunistically in PR #35 (if zero regression on `JSON.parse`), or leave it alone?
