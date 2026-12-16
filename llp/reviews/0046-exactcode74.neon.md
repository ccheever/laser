# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/exactcode74.txt, SHA-256 64c215640349d0151127b69a0409e45fbda55fc566b78817606e962082d42234

**Concrete Defects & Fixes (Before Landing)**

1. **Lean `transfer` omits `< 16` register bounds (critical):** `freeReg` checks `bs`/`cs` membership, not `r < 16`. Non-wide loads (`!wide && reads w`) therefore admit clobbering `x16..x30` (frame `x16`, status `x24`, `x29`, `x30`/LR). **Fix:** enforce `dst w < 16` and `(!pair || b < 16)` in `transfer` (or `r < 16` in `freeReg`).
2. **Darwin arm64 `d8..d15` ABI clobber:** The bridge saves only `x19..x24, x29, x30`, yet `transfer` (`wide` `ldp`) and `plain` (`movi`/vector ops) admit writes to callee-saved `v8..v15`. **Fix:** forbid destination regs `8..15` in Lean or save/restore `d8..d15` in `assembly.rs` and `expected.rs`.
3. **Fragile counter retirement (`credit.rs`):** `clocks()` ignores post-retirement `sub` only when immediately preceded by `mov`, and misses trailing `cbz` uses when computing `stop`. **Fix:** derive `stop` from control-flow reachability over actual counter uses.
4. **Proof replay (`replay_certificate`):** Exact string matching on `[propext, Classical.choice, Quot.sound]` breaks if a proof uses fewer axioms. **Fix:** accept any subset of those three axioms, verify `checked`'s type, and assert `candidate.words` ends with `image`.
5. **CLI, releases & bounds:** `test_region` rejects `--json --exact-body` order and overwrites `trial.*` across runs; parse flags order-independently and use distinct filenames. Emit `0` in the C guard when `0 ∈ b.released` to match `Budget.ask`. For `TIME`, `sites.len()` is coarse against `LIMIT` and can reject valid long inputs; allow tighter loop rates. (`early`/`checkExit` and `Budget.released` transitions are otherwise sound.)

**Challenging the Rust Comparison & Faster K Route**

The Rust pipeline pays avoidable costs without adding guarantees: it serializes up to `10^7` trace words to disk, compares them in the guarded run, then reads and discards them in the exact run; it re-elaborates `MODEL` and `Std` from scratch in Lean every invocation; and it interprets K per case.

**Faster K route preserving guarantees:** Precompile `RegionCredits.lean` to an `.olean` (importing it rather than embedding via `include_str!`) and cache Lean-verified certificates by `(image_blake3, views)` while keeping the identical kernel `decide` check. Run K via a compiled/cached K evaluator, validate the guarded trace with an in-memory rolling hash instead of disk I/O, and pass only inputs plus expected outputs to the exact binary.
