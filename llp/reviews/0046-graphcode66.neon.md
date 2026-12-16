# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/graphcode66.txt, SHA-256 65326a1ce3265ff7fa9d877c207ff83965290042636d6abbe32a70a21c6ade50

### Compiler Correctness Review — LLP 0046.044

**1. Register, Branch, Loan & ISA Bugs**
- **W/X width erasure (soundness):** `flow.rs` tracks registers as untyped `0..15`. Thus `initial.lsrm` passes with `bind w3 = len(uses)` followed by `subs x3, x3, #1`, reading uninitialized upper 32 bits of `x3` unless an entry adapter zero-extends `w3`. Worse, `State::along` ignores width on `Test::Zero(r, _, zero)`: `cbnz x3, present` on a `W` length binding falsely derives `nonempty` and marks `ldr x0, [x0]` as `nonempty_first_element` even if `w3 == 0` with non-zero high bits. *Fix:* Track register width (`W`/`X`), require `W` for `Length` tests, and reject `X` reads of `W` bindings without a widening write.
- **Latent `ldr`/`str` encoding bug:** `isa::memory` uses unsigned-offset opcode `0x01000000` (`imm12` at `[21:10]`, scaled) for `Mode::Offset` but writes `(delta & 511) << 12` (`imm9`), working only because `delta == 0`. *Fix:* Encode scaled `imm12` or assert `delta == 0`.
- **`Add` shift check:** `replay.rs` checks `bits[a] + (bits[b] << k)` in `u128` without masking `bits[b] << k` to 64 bits. *Fix:* Enforce 64-bit shift/overflow semantics before loan bounds checks.

**2. CLI Issues**
- `query` hardcodes `budget = 1_000_000` for both Arm64 and Pilot steps; large inputs can exhaust Pilot first. Separate and expose budgets.
- `inspect` re-parses raw lines for `bind`/`returns` instead of printing parsed bindings, and formats JSON `open` via Rust `{open:?}` `Debug`.
- `replay` stops at the first failure and rejects comment lines.

**3. Coverage & Inherited Proof Overclaims**
- Matching `.043` words checks encoding only, not `.043` proofs.
- All 113 `scan.cases` use `g.empty()` (all-zero `incoming`/`after`, equal lengths) and all 1095 `join.cases` come from valid `walk_graph` runs—never testing `invalid:`, `b.ne invalid`, `cbnz x8, invalid`, `cbz w3, done`, `cbz x5, done`, or `b.hs common`. Add negative/edge cases before claiming differential coverage.

**4. Rust Comparisons & How K Can Beat Rust**
- `walk_graph.rs` is scalar with per-access bounds checks on every slice (`rows`, `defs`, `uses`, `after`, indirect `incoming[t/4]`). Comparing hand NEON against it is misleading; fair baselines require zipped-slice loops and safe `aarch64` NEON intrinsics.
- **How K beats safe Rust with equal guarantees:** (1) bind a once-checked `valid(g)` witness to erase indirect `incoming[t/4]` bounds checks safe Rust cannot elide; (2) fuse scan, sweep, and handlers in one region, keeping `q0..q3` live without ABI spills; (3) pin deterministic NEON schedules without LLVM regressions.
